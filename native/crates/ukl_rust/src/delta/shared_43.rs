//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_line`, called.
pub(super) unsafe extern "C" fn i83a7116ea6bc99f6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3: u64, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u64;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v350: u64;
	let mut v131: R<4>;
	let mut v341: u64;
	let mut v133: R<4>;
	let mut v344: u64;
	let mut v135: R<4>;
	let mut v347: u64;
	let mut v137: R<4>;
	let mut v352: u64;
	let mut v139: R<4>;
	let mut v343: u64;
	let mut v141: R<4>;
	let mut v346: u64;
	let mut v143: R<4>;
	let mut v349: u64;
	let mut v145: R<4>;
	let mut v342: u64;
	let mut v147: R<4>;
	let mut v345: u64;
	let mut v149: R<4>;
	let mut v348: u64;
	let mut v151: R<4>;
	let mut v351: u64;
	let mut v163: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<2>;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v287: R<2>;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v290: bool;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v292: R<2>;
	let mut v208: u32;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v293: R<2>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v209: bool;
	let mut v329: u32;
	let mut v332: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v337: R<2>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v32 = 0u32;
		v43 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(splat(v43 as u32), mul_r(splat(4u32 as u32), a5));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v45), 1);
		v50 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a5));
		v51 = add_r(v48, splat(16u32 as u32));
		v54 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v51), 1);
		v55 = add_r(v48, splat(20u32 as u32));
		v58 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v55), 1);
		v59 = add_r(v48, splat(36u32 as u32));
		v62 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v59), 1);
		v63 = add_r(v48, splat(40u32 as u32));
		v66 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v63), 1);
		v67 = add_r(v50, splat(416u32 as u32));
		v69 = add64(splat64(a2 as u64), cat_w(v67, R([vdupq_n_u32(0); 2])));
		v70 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v67), 1);
		{ let i = words2(v67); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v72 = ceq_r(v58, splat(0u32 as u32));
		v73 = v72;
		v74 = bic_r(v8, v73);
		v77 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v62)), splat(12u32 as u32));
		v80 = ldg_u32_o(base_on(&v74, 0u64.wrapping_add((a1 as u64))), ix_on(v74, v77), 1);
		v83 = orr_r(v72, cne_r(v80, splat(0u32 as u32)));
		v84 = and_r(v8, v83);
		v85 = any(&v84);
		if v85 {
			v87 = add_r(v50, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v87, 1, v84, splat(0u32 as u32));
			v93 = v84;
			break 'b3;
		} else {
			v93 = v25;
			break 'b3;
		}
	}
	v94 = bic_r(v8, v93);
	v95 = any(&v94);
	if v95 {
		'b8: {
			v97 = (l64(a0)[first(&v94) & 7] as u64);
			v99 = eq64(a0, splat64(v97 as u64));
			v100 = bic_r(v94, v99);
			v101 = any(&v100);
			if v101 {
				v104 = (fp as u64).wrapping_add(10240);
				v105 = (fp as u64).wrapping_add(31232);
				{ let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a3 as u64); let c2: R<4> = splat64(a2 as u64); i665e3a0ce358e39a(cx, fp.wrapping_add(20480), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a5[0], a5[1], v48[0], v48[1], v104.wrapping_sub(v105)) };
				break 'b8;
			} else {
				v109 = (fp as u64).wrapping_add(10240);
				v110 = (fp as u64).wrapping_add(31232);
				ibeb4345b761797de(cx, fp.wrapping_add(20480), v94[0], v94[1], v97, a1, a3, a2, a5[0], a5[1], v48[0], v48[1], v109.wrapping_sub(v110));
				break 'b8;
			}
		}
		'b11: {
			v115 = ceq_r(v54, splat(4294967295u32 as u32));
			v116 = bic_r(v94, v115);
			v119 = bsl_w(v116, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v54, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v120 = add_r(v50, splat(420u32 as u32));
			v123 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v94, v120), 1);
			v124 = cat_w(v123, R([vdupq_n_u32(0); 2]));
			v126 = eq64(v124, splat64(0u64 as u64));
			v127 = and_r(v94, v126);
			v128 = bsl_w(v127, splat64(1u64 as u64), v124);
			v129 = fla((fp as u64).wrapping_add(14848), 4);
			v350 = (fp as u64).wrapping_add(14848);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(15104), 4);
			v341 = (fp as u64).wrapping_add(15104);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(15360), 4);
			v344 = (fp as u64).wrapping_add(15360);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(15616), 4);
			v347 = (fp as u64).wrapping_add(15616);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(16128), 4);
			v352 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v139 = fla((fp as u64).wrapping_add(16384), 4);
			v343 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v141 = fla((fp as u64).wrapping_add(16640), 4);
			v346 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v143 = fla((fp as u64).wrapping_add(16896), 4);
			v349 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v145 = fla((fp as u64).wrapping_add(17152), 4);
			v342 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v147 = fla((fp as u64).wrapping_add(17408), 4);
			v345 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(17664), 4);
			v348 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v151 = fla((fp as u64).wrapping_add(17920), 4);
			v351 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				i7ffc744f9987c37c(cx, fp.wrapping_add(20480), v94[0], v94[1], a2, v50[0], v50[1], a6, a5[0], a5[1]);
				v163 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v157 = fla((fp as u64).wrapping_add(10240), 64);
					v158 = { let c0: R<2> = splat(0u32 as u32); let c1: R<4> = splat64(a2 as u64); i4f234e265c11608b(cx, fp.wrapping_add(20480), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], v341, v342, c1[0], c1[1], c1[2], c1[3], false, v343) };
					v159 = v158;
					v160 = and_r(v94, v159);
					v161 = any(&v160);
					if v161 {
						v191 = { let c0: R<2> = splat(1u32 as u32); let c1: R<4> = splat64(a2 as u64); i4f234e265c11608b(cx, fp.wrapping_add(20480), v160[0], v160[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], v344, v345, c1[0], c1[1], c1[2], c1[3], false, v346) };
						v192 = bsl_r(v160, v191, v158);
						v195 = v192;
						break 'b15;
					} else {
						v195 = v158;
						break 'b15;
					}
				}
				'b23: {
					v196 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
					v199 = orr_r(v196, ceq_r(v195, R([vdupq_n_u32(0); 2])));
					v200 = and_r(v94, v199);
					v201 = bic_r(v94, v199);
					v202 = any(&v200);
					if v202 {
						ide25f6e30bb81073(cx, fp.wrapping_add(20480), v200[0], v200[1], a2, v50[0], v50[1]);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v208 = 3u32;
						break 'b23;
					} else {
						v208 = v32;
						break 'b23;
					}
				}
				v209 = any(&v201);
				if v209 {
					'b33: {
						v211 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v212 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v213 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v214 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v215 = clt_r(v211, v213);
						v216 = ceq_r(v211, v213);
						v220 = orr_r(v215, and_r(v216, lt64(v212, v214)));
						v221 = bic_r(v201, v220);
						v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
						v223 = and_r(v201, v220);
						v224 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v225 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v226 = bsl_w(v221, v225, v224);
						v227 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v228 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v229 = bsl_r(v221, v228, v227);
						v231 = bsl_r(v201, bsl_r(v221, splat(1u32 as u32), splat(2u32 as u32)), splat(v208 as u32));
						v232 = ceq_r(v70, splat(2u32 as u32));
						v233 = v232;
						v234 = bic_r(v201, v233);
						v235 = any(&v234);
						if v235 {
							v238 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v240 = { let c0: R<4> = shr64(v238, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(20480), v234[0], v234[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3]) };
							v242 = bsl_r(v234, ge64(v240, splat64(250u64 as u64)), v232);
							v245 = v242;
							break 'b33;
						} else {
							v245 = v232;
							break 'b33;
						}
					}
					'b36: {
						v246 = v245;
						v247 = and_r(v201, v246);
						v248 = any(&v247);
						if v248 {
							v252 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)); let c2: R<4> = splat64(a2 as u64); id2ecc3c6a7d3b0e9(cx, fp.wrapping_add(20480), v247[0], v247[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c2[0], c2[1], c2[2], c2[3]) };
							v253 = bsl_r(v247, v252, v245);
							v256 = v253;
							break 'b36;
						} else {
							v256 = v245;
							break 'b36;
						}
					}
					'b39: {
						v257 = v256;
						v258 = and_r(v201, v257);
						v259 = any(&v258);
						if v259 {
							v261 = { let c0: R<2> = splat(2u32 as u32); let c1: R<4> = splat64(a2 as u64); i4f234e265c11608b(cx, fp.wrapping_add(20480), v258[0], v258[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], v347, v348, c1[0], c1[1], c1[2], c1[3], false, v349) };
							v262 = bsl_r(v258, v261, v256);
							v265 = v262;
							break 'b39;
						} else {
							v265 = v256;
							break 'b39;
						}
					}
					'b42: {
						v266 = v265;
						v267 = and_r(v201, v266);
						v268 = any(&v267);
						if v268 {
							v270 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v271 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v272 = clt_r(v270, v229);
							v273 = ceq_r(v270, v229);
							v277 = bsl_r(v267, orr_r(v272, and_r(v273, lt64(v271, v226))), v265);
							v280 = v277;
							break 'b42;
						} else {
							v280 = v265;
							break 'b42;
						}
					}
					v281 = v280;
					v282 = and_r(v201, v281);
					v283 = bsl_r(v282, splat(2u32 as u32), v222);
					v284 = bsl_r(v282, splat(5u32 as u32), v231);
					v285 = { let c0: R<4> = splat64(a2 as u64); i4f234e265c11608b(cx, fp.wrapping_add(20480), v201[0], v201[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], v283[0], v283[1], v350, v351, c0[0], c0[1], c0[2], c0[3], true, v352) };
					v163 = v284;
					break 'b11;
				} else {
					v163 = splat(v208 as u32);
					break 'b11;
				}
			}
		}
		v164 = add_r(v50, splat(0u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
		v167 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v94, shr64(v167, (16u64 as u32) % 64));
		v170 = add_r(v50, splat(8u32 as u32));
		v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
		v173 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v94, shr64(v173, (16u64 as u32) % 64));
		v176 = add_r(v50, splat(16u32 as u32));
		v178 = add64(splat64(a2 as u64), cat_w(v176, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v176); stj_u32(v94, v163, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v180 = add_r(v50, splat(20u32 as u32));
		v182 = add64(splat64(a2 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
		v183 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v180, 1, v94, v183);
		v185 = add_r(v48, splat(44u32 as u32));
		v187 = add64(splat64(a1 as u64), cat_w(v185, R([vdupq_n_u32(0); 2])));
		v188 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v185), 1);
		v189 = add_r(v48, splat(48u32 as u32));
		(v287, v288, v289) = (v94, 0u32, v189);
		'l14: loop {
			'b22: {
				v290 = any(&v287);
				if v290 {
					v306 = add_r(v48, splat(24u32 as u32));
					v309 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v287, v306), 1);
					v311 = clt_r(splat(v288 as u32), v309);
					v312 = and_r(v287, v311);
					v313 = any(&v312);
					if v313 {
						v316 = add_r(v289, splat(8u32 as u32));
						v319 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v312, v316), 1);
						v324 = bsl_r(v312, add_r(v289, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v319)))), v289);
						v325 = bic_r(v312, v93);
						v326 = any(&v325);
						if v326 {
							v329 = v288.wrapping_add(1u32);
							(v287, v288, v289) = (v325, v329, v324);
							continue 'l14;
						} else {
							v292 = v324;
							break 'b22;
						}
					} else {
						v292 = v289;
						break 'b22;
					}
				} else {
					v292 = v289;
					break 'b22;
				}
			}
			'b30: {
				v293 = add_r(v292, splat(12u32 as u32));
				v295 = add64(splat64(a1 as u64), cat_w(v293, R([vdupq_n_u32(0); 2])));
				v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
				v297 = and_r(v296, splat(16777216u32 as u32));
				v298 = add_r(v50, splat(24u32 as u32));
				v299 = add_r(v50, splat(1704u32 as u32));
				v300 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); i06669ab51058fd3f(cx, fp.wrapping_add(20480), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v62[0], v62[1], v66[0], v66[1], v48[0], v48[1], c1[0], c1[1], c1[2], c1[3], v298[0], v298[1], v299[0], v299[1], true) };
				v302 = cne_r(v300, splat(0u32 as u32));
				v303 = and_r(v94, v302);
				v304 = any(&v303);
				if v304 {
					v332 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); i06669ab51058fd3f(cx, fp.wrapping_add(20480), v303[0], v303[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v62[0], v62[1], v66[0], v66[1], v48[0], v48[1], c1[0], c1[1], c1[2], c1[3], v298[0], v298[1], v299[0], v299[1], false) };
					{ let i = words2(v176); stj_u32(v303, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			{ let i = words2(v185); stj_u32(v94, v188, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v337 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
			{ let i = words2(v293); stj_u32(v94, orr_r(v337, v297), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `intern_made_hash_inner`, called.
pub(super) unsafe extern "C" fn i83dc9341cf9a2a36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v9: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: R<2>;
	let mut v138: R<4>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(39936);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23040), v9[0], v9[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v9) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(23040), v9[0], v9[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23040), v9[0], v9[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v86 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v9, v93);
			v95 = bic_r(v9, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v95[0], v95[1], v48, v99);
				v102 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v95[0], v95[1], v48, v102);
				v104 = (fp as u64).wrapping_add(20224);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(20232);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v112 = (((v100.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v113 = add_r(splat(v112 as u32), v86);
				v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v95[0], v95[1], v48, v115);
				v117 = fla((fp as u64).wrapping_add(21504), 24);
				v118 = i60083eb5f497cf50(cx, fp.wrapping_add(23040), v95[0], v95[1], v100, v116, v113[0], v113[1], v117[0], v117[1], v117[2], v117[3]);
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v95, v120);
				v122 = orr_r(v94, v121);
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					v127 = i2d00baf51ee00cac(cx, fp.wrapping_add(23040), v123[0], v123[1], v117[0], v117[1], v117[2], v117[3]);
					v128 = { let c0: R<4> = splat64(v104 as u64); if3e5561f28ba5938(cx, fp.wrapping_add(23040), v123[0], v123[1], c0[0], c0[1], c0[2], c0[3], v117[0], v117[1], v117[2], v117[3], v127[0], v127[1], v127[2], v127[3]) };
					v130 = cne_r(v128, splat(4294967295u32 as u32));
					v131 = and_r(v123, v130);
					v132 = any(&v131);
					if v132 {
						v136 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v113));
						v138 = add64(splat64(v100 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
						stg_u64_o((0u64.wrapping_add((v100 as u64))) as *mut u8, v136, 1, v131, cat_w(v128, R([vdupq_n_u32(0); 2])));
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
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn i841dbefffa75ffa6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ia5c343e72bbdea7a(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id800ccd59a2b2174(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_maps_in`, called.
pub(super) unsafe extern "C" fn i845122a0d6174191(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i847294dca23df8ab(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v101: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v118: R<2>;
	'b5: {
		v8 = k;
		v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v24 = iac3b5f1e787af695(cx, fp.wrapping_add(3584), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v23[0], v23[1]);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i05f56ea94553912a(cx, fp.wrapping_add(3584), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }); i670813c80ae001a7(cx, fp.wrapping_add(3584), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, c0[0], c0[1]) };
					v46 = { let c0: R<2> = and_r(v25, splat(1023u32 as u32)); idb86b833c9d4c261(cx, fp.wrapping_add(5632), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v44[0], v44[1], c0[0], c0[1], 8u32) };
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<2, 4>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = i07e2febf9a8e2eb6(cx, fp.wrapping_add(3584), v107[0], v107[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 1u32, v97[0], v97[1]);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<2, 4>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `wv_head_col`, called.
pub(super) unsafe extern "C" fn i84b64729cd6de1a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(38912), 280);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							v122 = (fp as u64).wrapping_add(38912);
							v123 = (fp as u64).wrapping_add(76288);
							{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(0u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(57344), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a6[0], a6[1], a6[2], a6[3], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1], c5[0], c5[1], v122.wrapping_sub(v123)) };
							break 'b9;
						} else {
							v127 = (fp as u64).wrapping_add(38912);
							v128 = (fp as u64).wrapping_add(76288);
							id0a79889cfb5e777(cx, fp.wrapping_add(57344), v82[0], v82[1], v90, v94, v99, v104, v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v127.wrapping_sub(v128));
							break 'b9;
						}
					}
					v132 = fla((fp as u64).wrapping_add(48128), 4);
					v134 = fla((fp as u64).wrapping_add(9472), 280);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(38912), &v82, 280);
					v140 = { let c0: R<2> = add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)); i2846a6bb399b625a(cx, fp.wrapping_add(30720), v82[0], v82[1], v134[0], v134[1], v134[2], v134[3], a7[0], a7[1], c0[0], c0[1]) };
					(v117, v118) = (v82, v140);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v142 = lda_u32(v60, v119);
					v149 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
					v150 = fla((fp as u64).wrapping_add(18688), 176);
					v152 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v153 = fla((fp as u64).wrapping_add(24320), 176);
					v154 = (l64(a0)[first(&v119) & 7] as u64);
					v156 = eq64(a0, splat64(v154 as u64));
					v157 = bic_r(v119, v156);
					v158 = (l64(a2)[first(&v119) & 7] as u64);
					v160 = eq64(a2, splat64(v158 as u64));
					v161 = bic_r(v119, v160);
					v162 = orr_r(v157, v161);
					v163 = (l64(a3)[first(&v119) & 7] as u64);
					v165 = eq64(a3, splat64(v163 as u64));
					v166 = bic_r(v119, v165);
					v167 = orr_r(v162, v166);
					v168 = (l64(v152)[first(&v119) & 7] as u64);
					v170 = eq64(v152, splat64(v168 as u64));
					v171 = bic_r(v119, v170);
					v172 = orr_r(v167, v171);
					v173 = any(&v172);
					if v173 {
						v176 = (fp as u64).wrapping_add(24320);
						v177 = (fp as u64).wrapping_add(48640);
						i211e4e83fa8f371f(cx, fp.wrapping_add(30720), v119[0], v119[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v149[0], v149[1], a3[0], a3[1], a3[2], a3[3], v152[0], v152[1], v152[2], v152[3], v176.wrapping_sub(v177));
						break 'b14;
					} else {
						v181 = (fp as u64).wrapping_add(24320);
						v182 = (fp as u64).wrapping_add(48640);
						iab1e514a895bba4d(cx, fp.wrapping_add(30720), v119[0], v119[1], v154, v158, v149[0], v149[1], v163, v168, v181.wrapping_sub(v182));
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(24320), &v119, 176);
				v193 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v149), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
				v194 = v193;
				v199 = { let c0: R<2> = add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)); i38f03686aebf9f29(cx, fp.wrapping_add(30720), v119[0], v119[1], a1[0], a1[1], a1[2], a1[3], v150[0], v150[1], v150[2], v150[3], v194[0], v194[1], v194[2], v194[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], c0[0], c0[1]) };
				v200 = bsl_w(v119, v199, v118);
				v87 = v200;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = i974d1aa1b2766df0(cx, fp.wrapping_add(0), v2[0], v2[1], v24, v28, v33, v38, v43, v48, v53, a7[0], a7[1], a8[0], a8[1], a9);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `rl_cell`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i84f5f6024d4263e8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: i64;
	let mut v34: bool;
	let mut v47: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v64: i64;
	'b3: {
		v1 = k;
		v18 = ieedcf983b93db33c(cx, fp.wrapping_add(9216), v1[0], v1[1], a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i480533afc1ac7d1b(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = (fp as u64).wrapping_add(7168);
					v30 = v27.wrapping_add((((v26 as u64)).wrapping_mul(8u64)));
					v32 = i480533afc1ac7d1b(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, a3, a4, 11u32.wrapping_add(v26));
					(((v30 as u64)) as *mut i64).write_unaligned(v32);
					v34 = any(&v1);
					if v34 {
						v47 = v26.wrapping_add(1u32);
						if v34 {
							if ((v47 < 4u32)) {
								v26 = v47;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = (fp as u64).wrapping_add(8192);
				v44 = i82b305398d5a143a(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, v42, v27, v43);
				if ((!v44)) {
					v24 = (0i64 as i64);
					break 'b3;
				} else {
					v56 = (((v43 as u64)) as *const u32).read_unaligned();
					v57 = ifb64803d849ff25c(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, v56);
					v58 = (fp as u64).wrapping_add(8196);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v63 = (((v57.wrapping_add(((v59.wrapping_add(324u32) as u64))) as u64)) as *const u32).read_unaligned();
					v64 = (v63 as i64);
					v24 = v64;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `rr_lang_name`, called.
pub(super) unsafe extern "C" fn i84fd98f5330245fa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	v3 = k;
	v12 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = 336u32.wrapping_add(4u32.wrapping_mul(v12));
	v18 = v16.wrapping_add(4u32.wrapping_mul(v14));
	v19 = fla((fp as u64).wrapping_add(1536), 24);
	zrob((fp as u64).wrapping_add(1536), &v3, 24);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(1536)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(1544), 24);
	v24 = cgt_r(a1, splat(0u32 as u32));
	v25 = and_r(v3, v24);
	v26 = bic_r(v3, v24);
	v29 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v32 = ldg_u32_o(base_on(&v25, 0u64.wrapping_add((a0 as u64))), ix_on(v25, v29), 1);
	stj_u32(v3, add_r(splat(v18 as u32), bsl_r(v26, splat(0u32 as u32), v32)), |j| (((fp as u64).wrapping_add(1544)).wrapping_add(j as u64 * 24)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(1548), 24);
	v38 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
	v41 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v38), 1);
	stj_u32(v3, add_r(splat(v18 as u32), v41), |j| (((fp as u64).wrapping_add(1548)).wrapping_add(j as u64 * 24)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(1552), 24);
	stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1552)).wrapping_add(j as u64 * 24)) as *mut u8);
	v46 = fla((fp as u64).wrapping_add(2560), 24);
	cpyb((fp as u64).wrapping_add(2560).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `kill_rank`, called.
pub(super) unsafe extern "C" fn i8511337393f8b868(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i9656ce3929c6e361(cx, fp.wrapping_add(2560), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], v17[0], v17[1], a2[0], a2[1]);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `wv_ends_here`, called.
pub(super) unsafe extern "C" fn i854c4450b3257660(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = { let c0: R<2> = splat(a3 as u32); ia34608639fe1a06c(cx, fp.wrapping_add(1536), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], c0[0], c0[1]) };
	v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `wave_source_scan`'s chunk of every lane.
pub(super) unsafe fn i8576a858b3ab7702(cx: Cx) {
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
	i9654b14558099b35(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn i8599eb3062ef839b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i87d1d70fc91f41ac(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v26 = lo::<2, 4>(shr64(v24, (32u64 as u32) % 64));
			v28 = { let c0: R<2> = (lo::<2, 4>(v24)); i0f343ca460e8a3fe(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v26[0], v26[1], c0[0], c0[1], 0u32, 1u32, a3[0], a3[1]) };
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = icdb0cc4ffde56a23(cx, fp.wrapping_add(0), v1[0], v1[1], v8, v12, v17, a3[0], a3[1]);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `order_passes_items_n`, called.
pub(super) unsafe extern "C" fn i85ab111ebaaf6b44(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		v10 = (fp as u64).wrapping_add(31744);
		i8370bbd65e280493(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, a1, a2, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `consolidate_open_items`'s chunk of every lane.
pub(super) unsafe fn i85eba761d4d6f6e2(cx: Cx) {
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
	ib00f154195c254a6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `fx_rounds_own`, called.
pub(super) unsafe extern "C" fn i86241acc8073d2db(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2[0], a2[1]);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn i8635b5492e585e0f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = fla((fp as u64).wrapping_add(17920), 368);
	v33 = add64(splat64(a2 as u64), v32);
	v34 = add64(v33, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 368), [(v30.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe extern "C" fn i865e546b5a8a383b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `phase_pscan`, called.
pub(super) unsafe extern "C" fn i8661e33e09069677(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v25: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v107: R<4>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v96: u32;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(splat(v21 as u32), v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(splat(v21 as u32), a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 2]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = (fp as u64).wrapping_add(4608);
						v53 = (fp as u64).wrapping_add(8704);
						i7f14204c8602f79f(cx, fp.wrapping_add(5632), v34[0], v34[1], v51[0], v51[1], a2[0], a2[1], a3, a4, v52.wrapping_sub(v53));
						v56 = any(&v41);
						if v56 {
							'b14: {
								v60 = cne_r(v51, splat(0u32 as u32));
								v61 = and_r(v41, v60);
								v62 = any(&v61);
								if v62 {
									v70 = lda_u64(a0, v61);
									v72 = lda_u32(add64(a0, splat64(56u64 as u64)), v61);
									v73 = fla((fp as u64).wrapping_add(4608), 8);
									v74 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v70, cat_w(add_r(v72, mul_r(splat(4u32 as u32), add_r(v22, v74))), R([vdupq_n_u32(0); 2]))), v61, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v83 = lda_u64(a0, v41);
							v85 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v88 = add64(v83, cat_w(add_r(v85, v46), R([vdupq_n_u32(0); 2])));
							v89 = fla((fp as u64).wrapping_add(4608), 8);
							v90 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v88, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v65 = fla((fp as u64).wrapping_add(4612), 8);
					v66 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v68 = bsl_r(v34, add_r(v22, v66), v22);
					if v35 {
						v96 = v21.wrapping_add(a3);
						(v20, v21, v22) = (v34, v96, v68);
						continue 'l1;
					} else {
						v25 = v68;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v99 = lda_u64(a0, v29);
			v101 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32_o(add64(v99, cat_w(add_r(v101, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 2]))), v29, v18);
			v107 = lda_u64(a0, v29);
			sta_u32_o(add64(v107, splat64(20u64 as u64)), v29, v25);
			v111 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v112 = (v111 as u32);
			v113 = (words2(v25)[first(&v29) & 7] as u32);
			v114 = ibd058c2e10885be6(cx, fp.wrapping_add(5632), v29[0], v29[1], a1, a5, 1u32, v112, v113);
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_may`, called.
pub(super) unsafe extern "C" fn i86a1f111f9c06cf5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v46: u32;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v81: bool;
	let mut v72: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v114: i64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v96: u8;
	let mut v97: u32;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v127: R<4>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v111: u32;
	let mut v148: u32;
	let mut v144: R<4>;
	let mut v128: u32;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v163: u32;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = ifb64803d849ff25c(cx, fp.wrapping_add(4096), v8[0], v8[1], a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b7: {
					v34 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v38 = (((base_on(&v29, (v24.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v43 = (((base_on(&v29, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v46 = (((base_on(&v29, (v24.wrapping_add(((v34 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((v46 & 16u32)) != 0u32);
					if v48 {
						v58 = (((base_on(&v29, (a0.wrapping_add(304u64) as u64)) as u64)) as *const u32).read_unaligned();
						v60 = bsl_r(v29, splat(if ((v38 == v58)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
						v63 = v60;
						break 'b7;
					} else {
						v63 = splat(if v48 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v65 = and_r(v63, splat(if ((v43 != 0u64)) { u32::MAX } else { 0 }));
				(v67, v68, v69) = (v29, 0u32, v65);
				'l8: loop {
					'b13: {
						v70 = any(&v67);
						if v70 {
							'b14: {
								v81 = (v68 < v38);
								if v81 {
									v84 = bsl_r(v67, v69, splat(if v81 { u32::MAX } else { 0 }));
									v87 = v84;
									break 'b14;
								} else {
									v87 = splat(if v81 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v67, v88);
							v90 = any(&v89);
							if v90 {
								v96 = (((v24.wrapping_add(((v34.wrapping_add(8u32).wrapping_add(v68) as u64))) as u64)) as *const u8).read_unaligned();
								v97 = (v96 as u32);
								v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v106 = bsl_r(v89, splat(if ((v97 == ((((v99.wrapping_shr(((4u32.wrapping_mul(v68) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v69);
								v107 = bic_r(v89, v31);
								v108 = any(&v107);
								if v108 {
									v111 = v68.wrapping_add(1u32);
									(v67, v68, v69) = (v107, v111, v106);
									continue 'l8;
								} else {
									v72 = v106;
									break 'b13;
								}
							} else {
								v72 = v69;
								break 'b13;
							}
						} else {
							v72 = v69;
							break 'b13;
						}
					}
					'b21: {
						v73 = bic_r(v29, v31);
						v75 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
						v76 = and_r(v73, v75);
						v77 = bic_r(v73, v76);
						v78 = bic_r(v77, v31);
						v79 = any(&v78);
						if v79 {
							'b26: {
								v114 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4096), v78[0], v78[1], a0, 0u32);
								v115 = a0.wrapping_add(304u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4096), v78[0], v78[1], a0, v139);
													v142 = i37a17a5977486fba(cx, fp.wrapping_add(4096), v78[0], v78[1], 0u64, 0u32, v138[0], v138[1], v138[2], v138[3], ((v140 as u64)));
													if v79 {
														v154 = v139.wrapping_add(1u32);
														if v79 {
															v157 = (((v115 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l34;
															} else {
																v144 = v142;
																break 'b31;
															}
														} else {
															v144 = v142;
															break 'b31;
														}
													} else {
														v144 = v142;
														break 'b31;
													}
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b31;
											}
										} else {
											v144 = splat64(2611923443488327891u64 as u64);
											break 'b31;
										}
									}
									v145 = i37a17a5977486fba(cx, fp.wrapping_add(4096), v78[0], v78[1], 0u64, 0u32, v144[0], v144[1], v144[2], v144[3], 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = ia0078430b1838a38(cx, fp.wrapping_add(4096), v78[0], v78[1], 0u64, 0u32, v127[0], v127[1], v127[2], v127[3]);
							v131 = ib3e1cad46e9fe488(cx, fp.wrapping_add(4096), v78[0], v78[1], v23, v128, v130[0], v130[1], v130[2], v130[3]);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v78, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v32);
							v136 = orr_r(v31, v134);
							(v120, v121) = (v136, v135);
							break 'b21;
						} else {
							(v120, v121) = (v31, v32);
							break 'b21;
						}
					}
					v122 = bic_r(v29, v120);
					v123 = any(&v122);
					if v123 {
						v163 = v30.wrapping_add(1u32);
						if v123 {
							if ((v163 < v26)) {
								(v29, v30, v31, v32) = (v122, v163, v120, v121);
								continue 'l3;
							} else {
								(v50, v51) = (v120, v121);
								break 'b4;
							}
						} else {
							(v50, v51) = (v120, v121);
							break 'b4;
						}
					} else {
						(v50, v51) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v50, v51) = (v12, splat(if v22 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v52 = bic_r(v8, v50);
	return bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
}

/// `sk_label_remove`, called.
pub(super) unsafe extern "C" fn i86b596c8a12848dc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = i551504f899cecefe(cx, fp.wrapping_add(2048), v22[0], v22[1], a0, a1[0], a1[1], a1[2], a1[3]);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v36 = bsl_w(v35, v32, splat64(a2 as u64));
		v38 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v39 = ne64(v38, a1);
		v42 = orr_r(v39, eq64(v36, splat64(0u64 as u64)));
		v43 = and_r(v22, v42);
		v44 = orr_r(v21, v43);
		v45 = bic_r(v22, v44);
		v46 = any(&v45);
		if v46 {
			v49 = a0.wrapping_add(64u64);
			v51 = mul64(mul64(splat64(2u64 as u64), v32), v36);
			v53 = sub64(v51, mul64(v36, v36));
			v54 = (((v49 as u64)) as *const u64).read_unaligned();
			(((v49 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v54 as u64), v53))[last(&v45)] as u64));
			v57 = v36;
			v58 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v25), 16);
			{ let i = words2(v25); stj_u64(v45, sub64(v58, v57), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v62 = eq64(v32, v36);
			v63 = and_r(v45, v62);
			v64 = any(&v63);
			if v64 {
				v67 = a0.wrapping_add(72u64);
				v68 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(1u64));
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

/// `po_arity`, called.
pub(super) unsafe extern "C" fn i86b67c4e637905d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: i64;
	let mut v22: i64;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v22 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(a2, splat(64u32 as u32));
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v26);
		v29 = any(&v27);
		if v29 {
			v31 = v18.wrapping_add(1960u32);
			v32 = add_r(splat(v31 as u32), a2);
			v35 = ldg_u8_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v27, v32), 1);
			v36 = v35;
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v40 = bsl_r(v28, splat(255u32 as u32), v39);
		v42 = cne_r(v40, splat(255u32 as u32));
		v43 = and_r(v0, v42);
		v44 = bic_r(v0, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ibf76dca83f15dcac(cx, fp.wrapping_add(10240), v44[0], v44[1], a0, a1, a2[0], a2[1]);
			v48 = i56aa21fd85eda3c0(cx, fp.wrapping_add(17920), v44[0], v44[1], a0, v24, v47[0], v47[1], 2u32);
			v49 = i56aa21fd85eda3c0(cx, fp.wrapping_add(17920), v44[0], v44[1], a0, v24, v47[0], v47[1], 3u32);
			v50 = i803b24d54c64bf35(cx, fp.wrapping_add(10240), v44[0], v44[1], a0, v20, v22, v48[0], v48[1], v48[2], v48[3], v49[0], v49[1], v49[2], v49[3]);
			v51 = bsl_r(v44, v50, v40);
			v54 = v51;
			break 'b6;
		} else {
			v54 = v40;
			break 'b6;
		}
	}
	return v54;
}

/// `wv_xemit`, called.
pub(super) unsafe extern "C" fn i86c478eee8c49f87(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(splat(a6 as u32), a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			i5f6287f5ee350f73(cx, fp.wrapping_add(11264), v1[0], v1[1], v15, a1[0], a1[1], a5, v20[0], v20[1], a4[0], a4[1], v24[0], v24[1], a3[0], a3[1]);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `cache_find`, called.
pub(super) unsafe extern "C" fn i86c99cf4fb736e56(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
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
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i430f0037dedd57b3(cx, fp.wrapping_add(2560), v1[0], v1[1], a1[0], a1[1], a2, a3[0], a3[1], a3[2], a3[3]);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i4373aea033c39b88(cx, fp.wrapping_add(2560), v52[0], v52[1], a0, v46[0], v46[1], a1[0], a1[1], a2, a3[0], a3[1], a3[2], a3[3]);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `clif_f17_start`, called.
pub(super) unsafe extern "C" fn i86de7c62a1e19df2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = iaa5aed799d97803e(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `clif_t_hop`, called.
pub(super) unsafe extern "C" fn i86e776246f397282(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i86ee0431690e0e8f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v160: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v163: R<2>;
	let mut v166: u64;
	let mut v173: u64;
	let mut v171: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(4u32 as u32));
		v38 = i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37[0], v37[1], 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = { let c0: R<2> = add_r(v37, splat(4u32 as u32)); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, c0[0], c0[1], 4u32) };
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = { let c0: R<2> = bsl_r(v67, v42, v64); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v59[0], v59[1], a0, v29, c0[0], c0[1], 2u32) };
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = { let c0: R<2> = bsl_r(v79, v42, v76); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 2u32) };
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = { let c0: R<2> = bsl_r(v132, v42, v129); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v125[0], v125[1], a0, v29, c0[0], c0[1], 8u32) };
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v156 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v157 = { let w0 = l64(v156); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
					v160 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v157))), v91);
					if v126 {
						v163 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v125, v163, v160);
						continue 'l4;
					} else {
						v94 = v160;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = { let c0: R<2> = bsl_r(v109, v42, v106); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 2u32) };
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = { let c0: R<2> = bsl_r(v118, v42, v115); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 8u32) };
			if ((v103 >= 8u32)) {
				v166 = (!0u64);
				v173 = v166;
				break 'b14;
			} else {
				v171 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v173 = v171;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v173 as u64));
	}
}

/// `order_seal_inner`, called.
pub(super) unsafe extern "C" fn i8724518ca607a245(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(47104);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(30208), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i21caf6f2fed31640(cx, fp.wrapping_add(30208), v5[0], v5[1], a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i7ae4700ab417ae6a(cx, fp.wrapping_add(30208), v5[0], v5[1], v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(24576), 144);
				v104 = (fp as u64).wrapping_add(24576);
				v105 = (fp as u64).wrapping_add(44544);
				ifc08821054c945a1(cx, fp.wrapping_add(30208), v100[0], v100[1], v50, v65, v68, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v111 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v113 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v114 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v100[0], v100[1], v50, v113);
				v115 = v114.wrapping_add(352u64);
				(((v115 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v111, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v100)] as u64));
				v119 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v100) as u64 * 144)) as *const u32).read_unaligned();
				ica34cdf70b8f8217(cx, fp.wrapping_add(30208), v100[0], v100[1], v114, v119);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_cell`, called.
pub(super) unsafe extern "C" fn i876a113f88796471(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u32;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = ia8e0026196548ce1(cx, fp.wrapping_add(5120), v0[0], v0[1], a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v18)).wrapping_add(a4), 1u32);
		v23 = (v22 as u32);
		if ((v23 != 255u32)) {
			v29 = v23;
			break 'b3;
		} else {
			v27 = ibdfec9902d14ba94(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1, a2, a6, a7);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn i878054e5d9600ae2(cx: Cx) {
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
	ice9098f3858a3ee5(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

