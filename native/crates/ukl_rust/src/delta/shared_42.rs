//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_line`, called.
pub(super) unsafe extern "C" fn i7dc42c5b6d7e201b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v36: u32;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v379: u64;
	let mut v161: R<4>;
	let mut v370: u64;
	let mut v163: R<4>;
	let mut v373: u64;
	let mut v165: R<4>;
	let mut v376: u64;
	let mut v167: R<4>;
	let mut v381: u64;
	let mut v169: R<4>;
	let mut v372: u64;
	let mut v171: R<4>;
	let mut v375: u64;
	let mut v173: R<4>;
	let mut v378: u64;
	let mut v175: R<4>;
	let mut v371: u64;
	let mut v177: R<4>;
	let mut v374: u64;
	let mut v179: R<4>;
	let mut v377: u64;
	let mut v181: R<4>;
	let mut v380: u64;
	let mut v193: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v208: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v317: R<2>;
	let mut v318: u32;
	let mut v319: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v320: bool;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v322: R<2>;
	let mut v238: u32;
	let mut v348: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v239: bool;
	let mut v358: u32;
	let mut v361: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v366: R<2>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v44 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v8);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(v44, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v8);
		v51 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v55 = lda_u32_o(add64(a1, cat_w(add_r(v49, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v59 = lda_u32_o(add64(a1, cat_w(add_r(v49, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v63 = lda_u32_o(add64(a1, cat_w(add_r(v49, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v67 = lda_u32_o(add64(a1, cat_w(add_r(v49, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v70 = add64(a2, cat_w(add_r(v51, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
		v71 = lda_u32(v70, v8);
		sta_u32(v70, v8, splat(0u32 as u32));
		v73 = ceq_r(v59, splat(0u32 as u32));
		v75 = orr_r(v73, ceq_r(v59, splat(5u32 as u32)));
		v77 = orr_r(v75, ceq_r(v59, splat(6u32 as u32)));
		v78 = v77;
		v79 = bic_r(v8, v78);
		v85 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v63)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v79);
		v88 = orr_r(v77, cne_r(v85, splat(0u32 as u32)));
		v89 = and_r(v8, v88);
		v90 = any(&v89);
		if v90 {
			sta_u32_o(add64(a2, cat_w(add_r(v51, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v89, splat(0u32 as u32));
			v98 = v89;
			break 'b3;
		} else {
			v98 = v25;
			break 'b3;
		}
	}
	v99 = bic_r(v8, v98);
	v100 = any(&v99);
	if v100 {
		'b8: {
			v102 = fla((fp as u64).wrapping_add(10240), 128);
			v103 = fla((fp as u64).wrapping_add(14336), 128);
			v104 = (l64(a0)[first(&v99) & 7] as u64);
			v106 = eq64(a0, splat64(v104 as u64));
			v107 = bic_r(v99, v106);
			v108 = (l64(a1)[first(&v99) & 7] as u64);
			v110 = eq64(a1, splat64(v108 as u64));
			v111 = bic_r(v99, v110);
			v112 = orr_r(v107, v111);
			v113 = (l64(a3)[first(&v99) & 7] as u64);
			v115 = eq64(a3, splat64(v113 as u64));
			v116 = bic_r(v99, v115);
			v117 = orr_r(v112, v116);
			v118 = (l64(a2)[first(&v99) & 7] as u64);
			v120 = eq64(a2, splat64(v118 as u64));
			v121 = bic_r(v99, v120);
			v122 = orr_r(v117, v121);
			v123 = any(&v122);
			if v123 {
				id863dd29aba6ee8e(cx, fp.wrapping_add(24576), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a3[0], a3[1], a3[2], a3[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], v49[0], v49[1]);
				v127 = fla((fp as u64).wrapping_add(36864), 128);
				cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(36864), &v99, 128);
				break 'b8;
			} else {
				i37528b015509d33a(cx, fp.wrapping_add(24576), v99[0], v99[1], v104, v108, v113, v118, a5[0], a5[1], v49[0], v49[1]);
				v131 = fla((fp as u64).wrapping_add(36864), 128);
				cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(36864), &v99, 128);
				break 'b8;
			}
		}
		cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(14336), &v99, 128);
		v136 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v138 = ceq_r(v136, splat(0u32 as u32));
		v139 = and_r(v99, v138);
		v140 = orr_r(v98, v139);
		v141 = bic_r(v99, v140);
		v142 = any(&v141);
		if v142 {
			'b13: {
				v145 = ceq_r(v55, splat(4294967295u32 as u32));
				v146 = bic_r(v141, v145);
				v149 = bsl_w(v146, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v55, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
				v153 = lda_u32_o(add64(a2, cat_w(add_r(v51, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v141);
				v154 = cat_w(v153, R([vdupq_n_u32(0); 2]));
				v156 = eq64(v154, splat64(0u64 as u64));
				v157 = and_r(v141, v156);
				v158 = bsl_w(v157, splat64(1u64 as u64), v154);
				v159 = fla((fp as u64).wrapping_add(18944), 4);
				v379 = (fp as u64).wrapping_add(18944);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v161 = fla((fp as u64).wrapping_add(19200), 4);
				v370 = (fp as u64).wrapping_add(19200);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v163 = fla((fp as u64).wrapping_add(19456), 4);
				v373 = (fp as u64).wrapping_add(19456);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v165 = fla((fp as u64).wrapping_add(19712), 4);
				v376 = (fp as u64).wrapping_add(19712);
				{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v167 = fla((fp as u64).wrapping_add(20224), 4);
				v381 = (fp as u64).wrapping_add(20224);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v169 = fla((fp as u64).wrapping_add(20480), 4);
				v372 = (fp as u64).wrapping_add(20480);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v171 = fla((fp as u64).wrapping_add(20736), 4);
				v375 = (fp as u64).wrapping_add(20736);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v173 = fla((fp as u64).wrapping_add(20992), 4);
				v378 = (fp as u64).wrapping_add(20992);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v175 = fla((fp as u64).wrapping_add(21248), 4);
				v371 = (fp as u64).wrapping_add(21248);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v177 = fla((fp as u64).wrapping_add(21504), 4);
				v374 = (fp as u64).wrapping_add(21504);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v179 = fla((fp as u64).wrapping_add(21760), 4);
				v377 = (fp as u64).wrapping_add(21760);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v181 = fla((fp as u64).wrapping_add(22016), 4);
				v380 = (fp as u64).wrapping_add(22016);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((a6 != 0u64)) {
					i96ab39ba24d90580(cx, fp.wrapping_add(24576), v141[0], v141[1], a2[0], a2[1], a2[2], a2[3], v51[0], v51[1], a6, a5[0], a5[1]);
					v193 = splat(4u32 as u32);
					break 'b13;
				} else {
					'b17: {
						v188 = { let c0: R<2> = splat(0u32 as u32); i2869145f00e5ba5f(cx, fp.wrapping_add(24576), v141[0], v141[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1], v102[2], v102[3], v149[0], v149[1], v149[2], v149[3], c0[0], c0[1], v370, v371, a2[0], a2[1], a2[2], a2[3], false, v372) };
						v189 = v188;
						v190 = and_r(v141, v189);
						v191 = any(&v190);
						if v191 {
							v221 = { let c0: R<2> = splat(1u32 as u32); i2869145f00e5ba5f(cx, fp.wrapping_add(24576), v190[0], v190[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1], v102[2], v102[3], v149[0], v149[1], v149[2], v149[3], c0[0], c0[1], v373, v374, a2[0], a2[1], a2[2], a2[3], false, v375) };
							v222 = bsl_r(v190, v221, v188);
							v225 = v222;
							break 'b17;
						} else {
							v225 = v188;
							break 'b17;
						}
					}
					'b25: {
						v226 = ceq_r(v188, R([vdupq_n_u32(0); 2]));
						v229 = orr_r(v226, ceq_r(v225, R([vdupq_n_u32(0); 2])));
						v230 = and_r(v141, v229);
						v231 = bic_r(v141, v229);
						v232 = any(&v230);
						if v232 {
							i13affeea7b8c0567(cx, fp.wrapping_add(24576), v230[0], v230[1], a2[0], a2[1], a2[2], a2[3], v51[0], v51[1]);
							{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v230, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v230, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v238 = 3u32;
							break 'b25;
						} else {
							v238 = v36;
							break 'b25;
						}
					}
					v239 = any(&v231);
					if v239 {
						'b35: {
							v241 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v242 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v243 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v244 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v245 = clt_r(v241, v243);
							v246 = ceq_r(v241, v243);
							v250 = orr_r(v245, and_r(v246, lt64(v242, v244)));
							v251 = bic_r(v231, v250);
							v252 = bsl_r(v251, splat(0u32 as u32), splat(1u32 as u32));
							v253 = and_r(v231, v250);
							v254 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v255 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v256 = bsl_w(v251, v255, v254);
							v257 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v258 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v259 = bsl_r(v251, v258, v257);
							v261 = bsl_r(v231, bsl_r(v251, splat(1u32 as u32), splat(2u32 as u32)), splat(v238 as u32));
							v262 = ceq_r(v71, splat(2u32 as u32));
							v263 = v262;
							v264 = bic_r(v231, v263);
							v265 = any(&v264);
							if v265 {
								v268 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v270 = { let c0: R<4> = shr64(v268, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(24576), v264[0], v264[1], c0[0], c0[1], c0[2], c0[3], v158[0], v158[1], v158[2], v158[3]) };
								v272 = bsl_r(v264, ge64(v270, splat64(250u64 as u64)), v262);
								v275 = v272;
								break 'b35;
							} else {
								v275 = v262;
								break 'b35;
							}
						}
						'b38: {
							v276 = v275;
							v277 = and_r(v231, v276);
							v278 = any(&v277);
							if v278 {
								v282 = { let c0: R<2> = add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)); ic8eb7f122e99a092(cx, fp.wrapping_add(24576), v277[0], v277[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1], v102[2], v102[3], v149[0], v149[1], v149[2], v149[3], a4[0], a4[1], a4[2], a4[3], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
								v283 = bsl_r(v277, v282, v275);
								v286 = v283;
								break 'b38;
							} else {
								v286 = v275;
								break 'b38;
							}
						}
						'b41: {
							v287 = v286;
							v288 = and_r(v231, v287);
							v289 = any(&v288);
							if v289 {
								v291 = { let c0: R<2> = splat(2u32 as u32); i2869145f00e5ba5f(cx, fp.wrapping_add(24576), v288[0], v288[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1], v102[2], v102[3], v149[0], v149[1], v149[2], v149[3], c0[0], c0[1], v376, v377, a2[0], a2[1], a2[2], a2[3], false, v378) };
								v292 = bsl_r(v288, v291, v286);
								v295 = v292;
								break 'b41;
							} else {
								v295 = v286;
								break 'b41;
							}
						}
						'b44: {
							v296 = v295;
							v297 = and_r(v231, v296);
							v298 = any(&v297);
							if v298 {
								v300 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v301 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v302 = clt_r(v300, v259);
								v303 = ceq_r(v300, v259);
								v307 = bsl_r(v297, orr_r(v302, and_r(v303, lt64(v301, v256))), v295);
								v310 = v307;
								break 'b44;
							} else {
								v310 = v295;
								break 'b44;
							}
						}
						v311 = v310;
						v312 = and_r(v231, v311);
						v313 = bsl_r(v312, splat(2u32 as u32), v252);
						v314 = bsl_r(v312, splat(5u32 as u32), v261);
						v315 = i2869145f00e5ba5f(cx, fp.wrapping_add(24576), v231[0], v231[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1], v102[2], v102[3], v149[0], v149[1], v149[2], v149[3], v313[0], v313[1], v379, v380, a2[0], a2[1], a2[2], a2[3], true, v381);
						v193 = v314;
						break 'b13;
					} else {
						v193 = splat(v238 as u32);
						break 'b13;
					}
				}
			}
			v196 = add64(a2, cat_w(add_r(v51, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
			v197 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			sta_u64_o(v196, v141, shr64(v197, (16u64 as u32) % 64));
			v202 = add64(a2, cat_w(add_r(v51, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v203 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			sta_u64_o(v202, v141, shr64(v203, (16u64 as u32) % 64));
			v208 = add64(a2, cat_w(add_r(v51, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			sta_u32(v208, v141, v193);
			v212 = add64(a2, cat_w(add_r(v51, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
			v213 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			sta_u32_o(v212, v141, v213);
			v217 = add64(a1, cat_w(add_r(v49, splat(44u32 as u32)), R([vdupq_n_u32(0); 2])));
			v218 = lda_u32(v217, v141);
			v219 = add_r(v49, splat(48u32 as u32));
			(v317, v318, v319) = (v141, 0u32, v219);
			'l16: loop {
				'b24: {
					v320 = any(&v317);
					if v320 {
						v338 = lda_u32(add64(a1, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v317);
						v340 = clt_r(splat(v318 as u32), v338);
						v341 = and_r(v317, v340);
						v342 = any(&v341);
						if v342 {
							v348 = lda_u32(add64(a1, cat_w(add_r(v319, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v341);
							v353 = bsl_r(v341, add_r(v319, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v348)))), v319);
							v354 = bic_r(v341, v140);
							v355 = any(&v354);
							if v355 {
								v358 = v318.wrapping_add(1u32);
								(v317, v318, v319) = (v354, v358, v353);
								continue 'l16;
							} else {
								v322 = v353;
								break 'b24;
							}
						} else {
							v322 = v319;
							break 'b24;
						}
					} else {
						v322 = v319;
						break 'b24;
					}
				}
				'b32: {
					v325 = add64(a1, cat_w(add_r(v322, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
					v326 = lda_u32(v325, v141);
					v327 = and_r(v326, splat(16777216u32 as u32));
					v328 = add_r(v51, splat(24u32 as u32));
					v329 = i7f19fb7fb70a73b1(cx, fp.wrapping_add(24576), v141[0], v141[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v63[0], v63[1], v67[0], v67[1], v49[0], v49[1], a2[0], a2[1], a2[2], a2[3], v328[0], v328[1], true);
					v331 = cne_r(v329, splat(0u32 as u32));
					v332 = and_r(v141, v331);
					v333 = any(&v332);
					if v333 {
						v361 = i7f19fb7fb70a73b1(cx, fp.wrapping_add(24576), v332[0], v332[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v63[0], v63[1], v67[0], v67[1], v49[0], v49[1], a2[0], a2[1], a2[2], a2[3], v328[0], v328[1], false);
						sta_u32(v208, v332, splat(3u32 as u32));
						break 'b32;
					} else {
						break 'b32;
					}
				}
				sta_u32(v217, v141, v218);
				v366 = lda_u32(v325, v141);
				sta_u32(v325, v141, orr_r(v366, v327));
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_source_write`'s chunk of every lane.
pub(super) unsafe fn i7ded2293a9fbff36(cx: Cx) {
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
	ice2df3ca1104a735(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `rg_read`, called.
pub(super) unsafe extern "C" fn i7e1a69f5c6519462(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	'b3: {
		v3 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = lda_u32_o(add64(a0, cat_w(a2, R([vdupq_n_u32(0); 2]))), v27);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
			v41 = and_r(v40, splat(255u32 as u32));
			v42 = cge_r(v41, splat(2u32 as u32));
			v46 = bsl_r(v34, ceq_r(and_r(v42, cle_r(v41, splat(5u32 as u32))), R([vdupq_n_u32(0); 2])), v32);
			v49 = v46;
			break 'b3;
		} else {
			v49 = v32;
			break 'b3;
		}
	}
	'b8: {
		v50 = v49;
		v51 = and_r(v3, v50);
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = add_r(a2, splat(32u32 as u32));
			v56 = add_r(v55, splat(16u32 as u32));
			v59 = lda_u32_o(add64(a0, cat_w(v55, R([vdupq_n_u32(0); 2]))), v52);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v66 = lda_u32_o(add64(a0, cat_w(add_r(v55, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v52);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
			v86 = ceq_r(v70, and_r(and_r(v74, ceq_r(and_r(v80, splat(255u32 as u32)), v24)), splat(1)));
			v87 = and_r(v52, v86);
			v88 = orr_r(v51, v87);
			v89 = bic_r(v52, v88);
			v90 = any(&v89);
			if v90 {
				v95 = v69;
				v96 = bic_r(v89, v95);
				v97 = bsl_r(v96, v56, v55);
				v98 = bsl_r(v96, v55, v56);
				v101 = lda_u32_o(add64(a0, cat_w(v98, R([vdupq_n_u32(0); 2]))), v89);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v113 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v121 = lda_u32_o(add64(a0, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v89);
				v123 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v130 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v126);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v146 = lda_u32_o(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123)))), R([vdupq_n_u32(0); 2]))), v136);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v153 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v149);
					v158 = orr_r(v147, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v153.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v123.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)));
					v159 = and_r(v136, v158);
					v160 = orr_r(v135, v159);
					v161 = bic_r(v136, v160);
					v162 = any(&v161);
					if v162 {
						v165 = bic_r(v161, v95);
						(((a3 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v165, splat(1u32 as u32), splat(0u32 as u32)))[last(&v161)] as u32));
						(((a4 as u64)) as *mut u32).write_unaligned((words2(v123)[last(&v161)] as u32));
						v169 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v93 = v169;
						break 'b8;
					} else {
						v93 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v93 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			} else {
				v93 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v93 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v93;
}

/// `wave_head_header`'s chunk of every lane.
pub(super) unsafe fn i7e522da4283f88f6(cx: Cx) {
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
	i3c9e5876488bcef6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `anti_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i7e8451f339828534(cx: Cx) {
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
	icb273c700a2f23eb(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `cand_key`, called.
pub(super) unsafe extern "C" fn i7ece06758c798ccd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: R<4>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v2 = k;
		v52 = fla((fp as u64).wrapping_add(0), 4);
		v53 = (fp as u64).wrapping_add(0);
		v55 = add64(v52, splat64(a5.wrapping_sub(v53) as u64));
		v10 = 0u32;
		v16 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = ia7b7cbbab1fe0bdb(cx, fp.wrapping_add(8192), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = i740c7dcd90488a9b(cx, fp.wrapping_add(15360), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3, true, v27[0], v27[1], a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = i740c7dcd90488a9b(cx, fp.wrapping_add(15360), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3, false, v27[0], v27[1], a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `k0_pass_scan_items`'s chunk of every lane.
pub(super) unsafe fn i7ee960a3c996c2c1(cx: Cx) {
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
	i973a395ec98c4184(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `sk_label_add`, called.
pub(super) unsafe extern "C" fn i7f1246e62f0ff73a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v6: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: R<2>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i551504f899cecefe(cx, fp.wrapping_add(2048), v26[0], v26[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					idc9c8c7917124dfa(cx, fp.wrapping_add(2048), v50[0], v50[1], a0);
					v54 = i551504f899cecefe(cx, fp.wrapping_add(2048), v50[0], v50[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words2(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words2(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `k0_own`, called.
pub(super) unsafe extern "C" fn i7f12de9d682b2804(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = ifcc284df5d35c633(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1[0], a1[1], 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

