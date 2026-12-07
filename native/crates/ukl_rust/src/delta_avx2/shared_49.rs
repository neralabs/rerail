//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia41cab752ca6d618(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: u64;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v350: u64;
	let mut v131: R<2>;
	let mut v341: u64;
	let mut v133: R<2>;
	let mut v344: u64;
	let mut v135: R<2>;
	let mut v347: u64;
	let mut v137: R<2>;
	let mut v352: u64;
	let mut v139: R<2>;
	let mut v343: u64;
	let mut v141: R<2>;
	let mut v346: u64;
	let mut v143: R<2>;
	let mut v349: u64;
	let mut v145: R<2>;
	let mut v342: u64;
	let mut v147: R<2>;
	let mut v345: u64;
	let mut v149: R<2>;
	let mut v348: u64;
	let mut v151: R<2>;
	let mut v351: u64;
	let mut v163: R<1>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<1>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v287: R<1>;
	let mut v288: u32;
	let mut v289: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v290: bool;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v292: R<1>;
	let mut v208: u32;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v293: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v209: bool;
	let mut v329: u32;
	let mut v332: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v337: R<1>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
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
		v69 = add64(splat64(a2 as u64), cat_w(v67, R([vdupq_n_u32(0); 1])));
		v70 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v67), 1);
		{ let i = words1(v67); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				ia3cb16dd89577e0f(cx, fp.wrapping_add(20480), v94, a0, splat64(a1 as u64), splat64(a3 as u64), splat64(a2 as u64), a5, v48, v104.wrapping_sub(v105));
				break 'b8;
			} else {
				v109 = (fp as u64).wrapping_add(10240);
				v110 = (fp as u64).wrapping_add(31232);
				i052c5674c8e7d870(cx, fp.wrapping_add(20480), v94, v97, a1, a3, a2, a5, v48, v109.wrapping_sub(v110));
				break 'b8;
			}
		}
		'b11: {
			v115 = ceq_r(v54, splat(4294967295u32 as u32));
			v116 = bic_r(v94, v115);
			v119 = bsl_w(v116, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v54, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v120 = add_r(v50, splat(420u32 as u32));
			v123 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v94, v120), 1);
			v124 = cat_w(v123, R([vdupq_n_u32(0); 1]));
			v126 = eq64(v124, splat64(0u64 as u64));
			v127 = and_r(v94, v126);
			v128 = bsl_w(v127, splat64(1u64 as u64), v124);
			v129 = fla((fp as u64).wrapping_add(14848), 4);
			v350 = (fp as u64).wrapping_add(14848);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(15104), 4);
			v341 = (fp as u64).wrapping_add(15104);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(15360), 4);
			v344 = (fp as u64).wrapping_add(15360);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(15616), 4);
			v347 = (fp as u64).wrapping_add(15616);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(16128), 4);
			v352 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v139 = fla((fp as u64).wrapping_add(16384), 4);
			v343 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v141 = fla((fp as u64).wrapping_add(16640), 4);
			v346 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v143 = fla((fp as u64).wrapping_add(16896), 4);
			v349 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v145 = fla((fp as u64).wrapping_add(17152), 4);
			v342 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v147 = fla((fp as u64).wrapping_add(17408), 4);
			v345 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(17664), 4);
			v348 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v151 = fla((fp as u64).wrapping_add(17920), 4);
			v351 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v94, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				if35242c8212326c0(cx, fp.wrapping_add(20480), v94, a2, v50, a6, a5);
				v163 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v157 = fla((fp as u64).wrapping_add(10240), 64);
					v158 = i861e831f70eaa88b(cx, fp.wrapping_add(20480), v94, a0, v157, v119, splat(0u32 as u32), v341, v342, splat64(a2 as u64), false, v343);
					v159 = v158;
					v160 = and_r(v94, v159);
					v161 = any(&v160);
					if v161 {
						v191 = i861e831f70eaa88b(cx, fp.wrapping_add(20480), v160, a0, v157, v119, splat(1u32 as u32), v344, v345, splat64(a2 as u64), false, v346);
						v192 = bsl_r(v160, v191, v158);
						v195 = v192;
						break 'b15;
					} else {
						v195 = v158;
						break 'b15;
					}
				}
				'b23: {
					v196 = ceq_r(v158, R([vdupq_n_u32(0); 1]));
					v199 = orr_r(v196, ceq_r(v195, R([vdupq_n_u32(0); 1])));
					v200 = and_r(v94, v199);
					v201 = bic_r(v94, v199);
					v202 = any(&v200);
					if v202 {
						i3b2db4800fbce8f6(cx, fp.wrapping_add(20480), v200, a2, v50);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v200, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v200, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
						v211 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v212 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v213 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v214 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v215 = clt_r(v211, v213);
						v216 = ceq_r(v211, v213);
						v220 = orr_r(v215, and_r(v216, lt64(v212, v214)));
						v221 = bic_r(v201, v220);
						v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
						v223 = and_r(v201, v220);
						v224 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v225 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v226 = bsl_w(v221, v225, v224);
						v227 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v228 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v229 = bsl_r(v221, v228, v227);
						v231 = bsl_r(v201, bsl_r(v221, splat(1u32 as u32), splat(2u32 as u32)), splat(v208 as u32));
						v232 = ceq_r(v70, splat(2u32 as u32));
						v233 = v232;
						v234 = bic_r(v201, v233);
						v235 = any(&v234);
						if v235 {
							v238 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v240 = ia85e6cf51a4b2785(cx, fp.wrapping_add(20480), v234, shr64(v238, (16u64 as u32) % 64), v128);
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
							v252 = i878cc45d9cecec58(cx, fp.wrapping_add(20480), v247, a0, v157, v119, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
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
							v261 = i861e831f70eaa88b(cx, fp.wrapping_add(20480), v258, a0, v157, v119, splat(2u32 as u32), v347, v348, splat64(a2 as u64), false, v349);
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
							v270 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v271 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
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
					v285 = i861e831f70eaa88b(cx, fp.wrapping_add(20480), v201, a0, v157, v119, v283, v350, v351, splat64(a2 as u64), true, v352);
					v163 = v284;
					break 'b11;
				} else {
					v163 = splat(v208 as u32);
					break 'b11;
				}
			}
		}
		v164 = add_r(v50, splat(0u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 1])));
		v167 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v94, shr64(v167, (16u64 as u32) % 64));
		v170 = add_r(v50, splat(8u32 as u32));
		v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
		v173 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v94, shr64(v173, (16u64 as u32) % 64));
		v176 = add_r(v50, splat(16u32 as u32));
		v178 = add64(splat64(a2 as u64), cat_w(v176, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v176); stj_u32(v94, v163, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v180 = add_r(v50, splat(20u32 as u32));
		v182 = add64(splat64(a2 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
		v183 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)) }]);
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v180, 1, v94, v183);
		v185 = add_r(v48, splat(44u32 as u32));
		v187 = add64(splat64(a1 as u64), cat_w(v185, R([vdupq_n_u32(0); 1])));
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
				v295 = add64(splat64(a1 as u64), cat_w(v293, R([vdupq_n_u32(0); 1])));
				v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
				v297 = and_r(v296, splat(16777216u32 as u32));
				v298 = add_r(v50, splat(24u32 as u32));
				v299 = add_r(v50, splat(1704u32 as u32));
				v300 = ia9defaba702eca46(cx, fp.wrapping_add(20480), v94, a0, splat64(a1 as u64), v62, v66, v48, splat64(a2 as u64), v298, v299, true);
				v302 = cne_r(v300, splat(0u32 as u32));
				v303 = and_r(v94, v302);
				v304 = any(&v303);
				if v304 {
					v332 = ia9defaba702eca46(cx, fp.wrapping_add(20480), v303, a0, splat64(a1 as u64), v62, v66, v48, splat64(a2 as u64), v298, v299, false);
					{ let i = words1(v176); stj_u32(v303, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			{ let i = words1(v185); stj_u32(v94, v188, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v337 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
			{ let i = words1(v293); stj_u32(v94, orr_r(v337, v297), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4566d0e3873dd41(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v2: R<1>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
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
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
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

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia48e6370cb6ee608(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v37 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R([{ let r = 0usize; vshlq_u32(v31.0[r], vdupq_n_s32(-3)) }]), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v81 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v75);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia49072bc4a784a84(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = i7623bcb39646094d(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))) }]));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = i7623bcb39646094d(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i254147a8e8173894(cx, fp.wrapping_add(0), v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `merge_enc_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4d277eaa5d5ddb9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<1>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i141ad6184d17b940(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = i3da52405010071fc(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = i3da52405010071fc(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = i3da52405010071fc(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				ib3774b2d662f427b(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				ic77230b1a267c3bd(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				ifd5b0e1151bbdb3b(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4e0d2f3ca153a14(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = if4daadd7ef98b7c7(cx, fp.wrapping_add(0), v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4eae47d9592c9fd(cx: Cx) {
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
	ia768c8b8ff133689(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4fb51f66cb67dbc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v5 = ic0781b3cb0fdab23(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			i74545e635a39fc7e(cx, fp.wrapping_add(9728), v8, a0, v5, v12.wrapping_sub(v13));
			v16 = ia15618b1143e5d82(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), a1, v5, v11, splat(a2 as u32));
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia50f60975fd395ae(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i3ba24d8e62929a27(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia51da58c4fe87654(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64, a4: u64) {
	let mut v3: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v64: u32;
	let mut v69: u32;
	let mut v71: u64;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: u32;
	v3 = k;
	v16 = and_r(a1, splat(7));
	v17 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-3)) }]);
	v18 = a2.checked_div(8u32).unwrap_or(0);
	(v20, v21) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v22 = ibe82f90df80a5566(cx, fp.wrapping_add(3584), v3, v20, v21);
			v24 = cge_r(v16, splat(v21 as u32));
			v25 = and_r(v3, v24);
			v27 = bsl_w(v25, add64(v20, v22), v20);
			v28 = any(&v3);
			if v28 {
				v35 = v21.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v35 < 8u32)) {
						(v20, v21) = (v27, v35);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v31 = ceq_r(v16, splat(7u32 as u32));
			v32 = and_r(v3, v31);
			v33 = any(&v32);
			if v33 {
				v43 = mul_r(splat(2u32 as u32), v17);
				v46 = add64(splat64(a3 as u64), mul64(cat_w(v43, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v43, 4, v32, (lo::<1, 2>(v27)));
				v49 = add_r(v43, splat(1u32 as u32));
				v52 = add64(splat64(a3 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v49, 4, v32, (lo::<1, 2>(shr64(v27, (32u64 as u32) % 64))));
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v18)) {
				(v61, v62, v63) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v64 = 2u32.wrapping_mul(v61);
					v69 = (((a3.wrapping_add((((v64.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v71 = ((v69 as u64)).wrapping_shl(32u64 as u32);
					v75 = (((a3.wrapping_add((((v64 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v77 = (v71 | ((v75 as u64)));
					v79 = clt_r(splat(v61 as u32), v17);
					v80 = bic_r(v3, v79);
					v82 = add64(v62, bsl_w(v80, splat64(0u64 as u64), splat64(v77 as u64)));
					v83 = v63.wrapping_add(v77);
					if v28 {
						v99 = v61.wrapping_add(1u32);
						if v28 {
							if ((v99 < v18)) {
								(v61, v62, v63) = (v99, v82, v83);
								continue 'l14;
							} else {
								(v85, v86) = (v82, v83);
								break 'b15;
							}
						} else {
							(v85, v86) = (v82, v83);
							break 'b15;
						}
					} else {
						(v85, v86) = (v82, v83);
						break 'b15;
					}
				}
			} else {
				(v85, v86) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v89 = sub64(add64(v85, v27), a0);
		v90 = fla((fp as u64).wrapping_add(3072), 16);
		v91 = add64(splat64(a4 as u64), v90);
		stj_u64(v3, v89, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		stj_u64(v3, splat64(v86 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		return ;
	}
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia538e8ccf4ae0d83(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i6fd46db680ba43a1(cx, fp.wrapping_add(3072), v1, a0, a3);
		v21 = if32143b614476747(cx, fp.wrapping_add(3072), v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i13287178e88f596d(cx, fp.wrapping_add(3072), v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = ic8ed645ea1364312(cx, fp.wrapping_add(3072), v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `pl_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia55a5d7a8b2c156f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v23, 1, v2, splat64(0u64 as u64));
	v27 = add_r(a1, splat(8u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v27, 1, v2, splat64(0u64 as u64));
	v31 = add_r(a1, splat(408u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v2, splat64(0u64 as u64));
	v35 = add_r(a1, splat(16u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v35, 1, v2, splat(0u32 as u32));
	v39 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v39, 1, v2, splat(0u32 as u32));
	v43 = add_r(a1, splat(416u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v2, splat(0u32 as u32));
	v47 = add_r(a1, splat(420u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v2, splat(0u32 as u32));
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words1(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words1(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words1(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words1(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words1(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words1(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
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

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia570fbb5e7cd6f21(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R([{ let r = 0usize; vshlq_u32(v31.0[r], vdupq_n_s32(-3)) }]), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ldg_u32_o(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia57401fb5bdf7d1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v15: u32;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v57: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: u64;
	let mut v175: i64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v275: i64;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v286: bool;
	let mut v662: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v313: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v346: i64;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v406: R<2>;
	let mut v408: i64;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v596: i64;
	let mut v597: R<2>;
	let mut v598: i64;
	let mut v600: i64;
	let mut v601: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v605: R<1>;
	let mut v606: u32;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v459: bool;
	let mut v615: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v472: i64;
	let mut v473: R<2>;
	let mut v474: i64;
	let mut v476: i64;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v579: i64;
	let mut v580: R<2>;
	let mut v581: i64;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v518: i64;
	let mut v519: R<2>;
	let mut v520: i64;
	let mut v522: i64;
	let mut v523: R<2>;
	let mut v632: i64;
	let mut v633: i64;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v527: R<1>;
	let mut v528: u32;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v649: u32;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v554: i64;
	let mut v555: i64;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v571: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v53 = i8a4c87052f2138e4(cx, fp.wrapping_add(6144), v1, a0, a2);
		if v53 {
			v55 = id745ac0c265e37c7(cx, fp.wrapping_add(6144), v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i3fb0740618ec27bf(cx, fp.wrapping_add(7168), v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v15);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = ie5a3c5463386e54b(cx, fp.wrapping_add(7168), v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7168), v94, a0, v79);
								v103 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i28f39247f30f7302(cx, fp.wrapping_add(6144), v112, a0, a2, v79);
									(v78, v79, v80, v81) = (v112, v116, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v120 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v121 = orr_r(v67, v89);
							(v124, v125) = (v121, v120);
							break 'b19;
						} else {
							(v124, v125) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v126 = bic_r(v86, v124);
					v127 = any(&v126);
					if v127 {
						'b24: {
							v129 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v126, a0, v85, 29u32);
							v131 = cne_r(v129, splat(4294967295u32 as u32));
							v132 = and_r(v126, v131);
							v133 = any(&v132);
							if v133 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v85)[last(&v132)] as u32));
								v137 = bsl_r(v132, splat(6u32 as u32), v125);
								v138 = orr_r(v124, v132);
								(v141, v142) = (v138, v137);
								break 'b24;
							} else {
								(v141, v142) = (v124, v125);
								break 'b24;
							}
						}
						v143 = bic_r(v126, v141);
						v144 = any(&v143);
						if v144 {
							'b29: {
								v146 = ic4f8be6c6f6548b1(cx, fp.wrapping_add(6144), v143, a0, a2, 28u32);
								v148 = cne_r(v146, splat(4294967295u32 as u32));
								v149 = and_r(v143, v148);
								v150 = any(&v149);
								if v150 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v154 = bsl_r(v149, splat(7u32 as u32), v142);
									v155 = orr_r(v141, v149);
									(v158, v159) = (v155, v154);
									break 'b29;
								} else {
									(v158, v159) = (v141, v142);
									break 'b29;
								}
							}
							v160 = bic_r(v143, v158);
							v161 = any(&v160);
							if v161 {
								v163 = (fp as u64).wrapping_add(1792);
								v164 = ia9079cde5222b417(cx, fp.wrapping_add(6144), v160, a0, v85, v163, a3);
								v166 = cne_r(v164, splat(4294967295u32 as u32));
								v167 = and_r(v160, v166);
								v168 = bsl_r(v167, v164, v159);
								v169 = orr_r(v158, v167);
								v170 = bic_r(v160, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v174 = a0.wrapping_add(176u64);
										v175 = (((v174 as u64)) as *const i64).read_unaligned();
										v176 = (a2 as i64);
										v177 = (((v163 as u64)) as *const i64).read_unaligned();
										i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v170, a1, 0u32, splat64(v175 as u64), splat64(v176 as u64), splat64(v177 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v179 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v170, a0, v85, 30u32);
										v181 = cne_r(v179, splat(4294967295u32 as u32));
										v182 = and_r(v170, v181);
										v183 = any(&v182);
										if v183 {
											v186 = if6c70f1b445e9ed7(cx, fp.wrapping_add(6144), v182, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v179, a3);
											v188 = cne_r(v186, splat(4294967295u32 as u32));
											v189 = and_r(v182, v188);
											v190 = bsl_r(v189, v186, v168);
											v191 = orr_r(v169, v189);
											(v194, v195) = (v191, v190);
											break 'b36;
										} else {
											(v194, v195) = (v169, v168);
											break 'b36;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										v199 = ic4f8be6c6f6548b1(cx, fp.wrapping_add(6144), v196, a0, a2, 27u32);
										v201 = ceq_r(v199, splat(4294967295u32 as u32));
										v202 = and_r(v196, v201);
										v203 = bsl_r(v202, splat(4294967295u32 as u32), v195);
										v204 = orr_r(v194, v202);
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b43: {
												v209 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7168), v205, a0, v199);
												v212 = cne_r(and_r(v209, splat(65535u32 as u32)), splat(23u32 as u32));
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v213)] as u32));
													v218 = bsl_r(v213, splat(8u32 as u32), v203);
													v219 = orr_r(v204, v213);
													(v222, v223) = (v219, v218);
													break 'b43;
												} else {
													(v222, v223) = (v204, v203);
													break 'b43;
												}
											}
											v224 = bic_r(v205, v222);
											v225 = any(&v224);
											if v225 {
												v227 = (((v71 as u64)) as *const u64).read_unaligned();
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = ie5a3c5463386e54b(cx, fp.wrapping_add(7168), v224, v227, v73, v228, v199);
												(v232, v233, v234, v235, v236) = (v224, v229, v222, splat((0i64 as i32) as u32), v223);
												'l46: loop {
													'b51: {
														v237 = any(&v232);
														if v237 {
															v245 = cne_r(v233, splat(4294967295u32 as u32));
															v246 = and_r(v232, v245);
															v247 = any(&v246);
															if v247 {
																'b56: {
																	v250 = i5f38ff0823a771e4(cx, fp.wrapping_add(6144), v246, a0, v233);
																	v252 = ceq_r(v250, R([vdupq_n_u32(0); 1]));
																	v253 = and_r(v246, v252);
																	v254 = bic_r(v246, v253);
																	v255 = bic_r(v254, v234);
																	v256 = any(&v255);
																	if v256 {
																		'b57: {
																			v259 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7168), v255, a0, v233);
																			v260 = and_r(v259, splat(65535u32 as u32));
																			v262 = ceq_r(v260, splat(25u32 as u32));
																			v263 = and_r(v255, v262);
																			v264 = bic_r(v255, v262);
																			v265 = any(&v263);
																			if v265 {
																				v275 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v276 = i2615a3ec02efd7ac(cx, fp.wrapping_add(6144), v263, a0, a1, a2, v235, v275, v233, a3);
																				v278 = cne_r(v276, splat(4294967295u32 as u32));
																				v279 = and_r(v263, v278);
																				v280 = bsl_r(v279, v276, v236);
																				v281 = orr_r(v234, v279);
																				(v284, v285) = (v280, v281);
																				break 'b57;
																			} else {
																				(v284, v285) = (v236, v234);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v286 = any(&v264);
																			if v286 {
																				'b67: {
																					v289 = ceq_r(v260, splat(26u32 as u32));
																					v290 = and_r(v264, v289);
																					v291 = bic_r(v264, v289);
																					v292 = any(&v290);
																					if v292 {
																						'b68: {
																							v304 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v290, a0, v233, 33u32);
																							v306 = ceq_r(v304, splat(4294967295u32 as u32));
																							v307 = and_r(v290, v306);
																							v308 = any(&v307);
																							if v308 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v307)] as u32));
																								v316 = bsl_r(v307, splat(9u32 as u32), v284);
																								v317 = orr_r(v285, v307);
																								(v320, v321) = (v317, v316);
																								break 'b68;
																							} else {
																								(v320, v321) = (v285, v284);
																								break 'b68;
																							}
																						}
																						v322 = bic_r(v290, v253);
																						v323 = bic_r(v322, v320);
																						v324 = any(&v323);
																						if v324 {
																							'b80: {
																								v326 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7168), v323, a0, v304);
																								v329 = cne_r(and_r(v326, splat(65535u32 as u32)), splat(25u32 as u32));
																								v330 = and_r(v323, v329);
																								v331 = any(&v330);
																								if v331 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v304)[last(&v330)] as u32));
																									v335 = bsl_r(v330, splat(10u32 as u32), v321);
																									v336 = orr_r(v320, v330);
																									(v339, v340) = (v336, v335);
																									break 'b80;
																								} else {
																									(v339, v340) = (v320, v321);
																									break 'b80;
																								}
																							}
																							v341 = bic_r(v323, v253);
																							v342 = bic_r(v341, v339);
																							v343 = any(&v342);
																							if v343 {
																								v346 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v347 = i2615a3ec02efd7ac(cx, fp.wrapping_add(6144), v342, a0, a1, a2, v235, v346, v304, a3);
																								v349 = cne_r(v347, splat(4294967295u32 as u32));
																								v350 = and_r(v342, v349);
																								v351 = bsl_r(v350, v347, v340);
																								v352 = orr_r(v339, v350);
																								(v311, v312) = (v351, v352);
																								break 'b67;
																							} else {
																								(v311, v312) = (v340, v339);
																								break 'b67;
																							}
																						} else {
																							(v311, v312) = (v321, v320);
																							break 'b67;
																						}
																					} else {
																						(v311, v312) = (v284, v285);
																						break 'b67;
																					}
																				}
																				v313 = any(&v291);
																				if v313 {
																					'b79: {
																						v356 = ceq_r(v260, splat(27u32 as u32));
																						v357 = and_r(v291, v356);
																						v358 = bic_r(v291, v356);
																						v359 = any(&v357);
																						if v359 {
																							'b81: {
																								v362 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v357, a0, v233, 35u32);
																								v364 = ceq_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = any(&v365);
																								if v366 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v365)] as u32));
																									v376 = bsl_r(v365, splat(11u32 as u32), v311);
																									v377 = orr_r(v312, v365);
																									(v380, v381) = (v377, v376);
																									break 'b81;
																								} else {
																									(v380, v381) = (v312, v311);
																									break 'b81;
																								}
																							}
																							v382 = bic_r(v357, v253);
																							v383 = bic_r(v382, v380);
																							v384 = any(&v383);
																							if v384 {
																								'b90: {
																									v386 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v383, a0, v233, 36u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = bic_r(v383, v388);
																									v390 = any(&v389);
																									if v390 {
																										v393 = ifd89d7f4b90916b7(cx, fp.wrapping_add(7168), v389, a0, v386);
																										v395 = bsl_r(v389, and_r(v393, splat(65535u32 as u32)), splat(0u32 as u32));
																										v398 = v395;
																										break 'b90;
																									} else {
																										v398 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v399 = ceq_r(v398, splat(31u32 as u32));
																									v401 = orr_r(v399, ceq_r(v398, splat(32u32 as u32)));
																									v402 = v401;
																									v403 = and_r(v383, v402);
																									v404 = any(&v403);
																									if v404 {
																										v406 = iaa64c152b94178e4(cx, fp.wrapping_add(6144), v403, a0, v362);
																										v408 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v410 = bsl_r(v403, eq64(v406, splat64(v408 as u64)), v401);
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = v401;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v414 = v413;
																									v415 = and_r(v383, v414);
																									v416 = any(&v415);
																									if v416 {
																										'b99: {
																											v418 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v415, a0, v233, 34u32);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v415, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v421)] as u32));
																												v434 = bsl_r(v421, splat(12u32 as u32), v381);
																												v435 = orr_r(v380, v421);
																												(v438, v439) = (v435, v434);
																												break 'b99;
																											} else {
																												(v438, v439) = (v380, v381);
																												break 'b99;
																											}
																										}
																										v440 = bic_r(v415, v253);
																										v441 = bic_r(v440, v438);
																										v442 = any(&v441);
																										if v442 {
																											'b111: {
																												v444 = v399;
																												v445 = and_r(v441, v444);
																												v446 = bic_r(v441, v444);
																												v447 = any(&v445);
																												if v447 {
																													'b114: {
																														v450 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v445, a0, v386, 39u32);
																														v452 = ceq_r(v450, splat(4294967295u32 as u32));
																														v453 = and_r(v445, v452);
																														v454 = any(&v453);
																														if v454 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v453)] as u32));
																															v462 = bsl_r(v453, splat(16u32 as u32), v439);
																															v463 = orr_r(v438, v453);
																															(v466, v467) = (v463, v462);
																															break 'b114;
																														} else {
																															(v466, v467) = (v438, v439);
																															break 'b114;
																														}
																													}
																													v468 = bic_r(v445, v253);
																													v469 = bic_r(v468, v466);
																													v470 = any(&v469);
																													if v470 {
																														v472 = (((v174 as u64)) as *const i64).read_unaligned();
																														v473 = sx64(v235);
																														v474 = ((-1i64 as i32) as i64);
																														v476 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v477 = iaa64c152b94178e4(cx, fp.wrapping_add(6144), v469, a0, v450);
																														i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v469, a1, 1u32, splat64(v472 as u64), splat64(v176 as u64), v473, splat64(v474 as u64), splat64(v476 as u64), v477);
																														v479 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v469, a0, v386, 30u32);
																														v481 = cne_r(v479, splat(4294967295u32 as u32));
																														v482 = and_r(v469, v481);
																														v483 = any(&v482);
																														if v483 {
																															v486 = if6c70f1b445e9ed7(cx, fp.wrapping_add(6144), v482, a0, a1, splat(a2 as u32), v235, v479, a3);
																															v488 = cne_r(v486, splat(4294967295u32 as u32));
																															v489 = and_r(v482, v488);
																															v490 = bsl_r(v489, v486, v467);
																															v491 = orr_r(v466, v489);
																															(v457, v458) = (v490, v491);
																															break 'b111;
																														} else {
																															(v457, v458) = (v467, v466);
																															break 'b111;
																														}
																													} else {
																														(v457, v458) = (v467, v466);
																														break 'b111;
																													}
																												} else {
																													(v457, v458) = (v439, v438);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v459 = any(&v446);
																												if v459 {
																													'b127: {
																														v494 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v446, a0, v386, 35u32);
																														v496 = ceq_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v446, v496);
																														v498 = any(&v497);
																														if v498 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v497)] as u32));
																															v508 = bsl_r(v497, splat(17u32 as u32), v457);
																															v509 = orr_r(v458, v497);
																															(v512, v513) = (v509, v508);
																															break 'b127;
																														} else {
																															(v512, v513) = (v458, v457);
																															break 'b127;
																														}
																													}
																													v514 = bic_r(v446, v253);
																													v515 = bic_r(v514, v512);
																													v516 = any(&v515);
																													if v516 {
																														v518 = (((v174 as u64)) as *const i64).read_unaligned();
																														v519 = sx64(v235);
																														v520 = ((-1i64 as i32) as i64);
																														v522 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v523 = iaa64c152b94178e4(cx, fp.wrapping_add(6144), v515, a0, v494);
																														i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v515, a1, 1u32, splat64(v518 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v522 as u64), v523);
																														if v516 {
																															(v527, v528, v529, v530) = (v515, 0u32, v513, v512);
																															'l138: loop {
																																'b145: {
																																	if ((v528 == 0u32)) {
																																		v537 = 34u32;
																																		break 'b145;
																																	} else {
																																		v537 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v538 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v527, a0, v386, v537);
																																	v540 = ceq_r(v538, splat(4294967295u32 as u32));
																																	v541 = and_r(v527, v540);
																																	v542 = any(&v541);
																																	if v542 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v541)] as u32));
																																		v545 = bsl_r(v541, splat(18u32 as u32), v529);
																																		v546 = orr_r(v530, v541);
																																		(v549, v550) = (v546, v545);
																																		break 'b150;
																																	} else {
																																		(v549, v550) = (v530, v529);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v551 = bic_r(v527, v549);
																																	v552 = any(&v551);
																																	if v552 {
																																		v554 = (((v174 as u64)) as *const i64).read_unaligned();
																																		v555 = (v528 as i64);
																																		i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v551, a1, 2u32, splat64(v554 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v555 as u64), cat_w(v538, R([vdupq_n_u32(0); 1])));
																																		v558 = i69997d8bffe2b82c(cx, fp.wrapping_add(6144), v551, a0, a1, v538, a3);
																																		v560 = cne_r(v558, splat(4294967295u32 as u32));
																																		v561 = and_r(v551, v560);
																																		v562 = bsl_r(v561, v558, v550);
																																		v563 = orr_r(v549, v561);
																																		(v566, v567) = (v563, v562);
																																		break 'b153;
																																	} else {
																																		(v566, v567) = (v549, v550);
																																		break 'b153;
																																	}
																																}
																																v568 = bic_r(v527, v566);
																																v569 = any(&v568);
																																if v569 {
																																	v571 = v528.wrapping_add(1u32);
																																	if v569 {
																																		if ((v571 < 2u32)) {
																																			(v527, v528, v529, v530) = (v568, v571, v567, v566);
																																			continue 'l138;
																																		} else {
																																			(v501, v502) = (v566, v567);
																																			break 'b122;
																																		}
																																	} else {
																																		(v501, v502) = (v566, v567);
																																		break 'b122;
																																	}
																																} else {
																																	(v501, v502) = (v566, v567);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v501, v502) = (v512, v513);
																															break 'b122;
																														}
																													} else {
																														(v501, v502) = (v512, v513);
																														break 'b122;
																													}
																												} else {
																													(v501, v502) = (v458, v457);
																													break 'b122;
																												}
																											}
																											v503 = bic_r(v441, v253);
																											v504 = bic_r(v503, v501);
																											v505 = any(&v504);
																											if v505 {
																												v579 = (((v174 as u64)) as *const i64).read_unaligned();
																												v580 = sx64(v235);
																												v581 = ((-1i64 as i32) as i64);
																												i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v504, a1, 2u32, splat64(v579 as u64), splat64(v176 as u64), v580, splat64(v581 as u64), splat64(v581 as u64), cat_w(v418, R([vdupq_n_u32(0); 1])));
																												v584 = i69997d8bffe2b82c(cx, fp.wrapping_add(6144), v504, a0, a1, v418, a3);
																												v586 = cne_r(v584, splat(4294967295u32 as u32));
																												v587 = and_r(v504, v586);
																												v588 = bsl_r(v587, v584, v502);
																												v589 = orr_r(v501, v587);
																												v590 = bic_r(v504, v589);
																												v592 = bsl_r(v590, add_r(v235, splat((1i64 as i32) as u32)), v235);
																												v593 = orr_r(v253, v590);
																												(v425, v426, v427, v428) = (v593, v589, v592, v588);
																												break 'b98;
																											} else {
																												(v425, v426, v427, v428) = (v253, v501, v235, v502);
																												break 'b98;
																											}
																										} else {
																											(v425, v426, v427, v428) = (v253, v438, v235, v439);
																											break 'b98;
																										}
																									} else {
																										(v425, v426, v427, v428) = (v253, v380, v235, v381);
																										break 'b98;
																									}
																								}
																								v429 = bic_r(v383, v425);
																								v430 = bic_r(v429, v426);
																								v431 = any(&v430);
																								if v431 {
																									v596 = (((v174 as u64)) as *const i64).read_unaligned();
																									v597 = sx64(v427);
																									v598 = ((-1i64 as i32) as i64);
																									v600 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v601 = iaa64c152b94178e4(cx, fp.wrapping_add(6144), v430, a0, v362);
																									i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v430, a1, 1u32, splat64(v596 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v600 as u64), v601);
																									if v431 {
																										(v605, v606, v607, v608) = (v430, 0u32, v428, v426);
																										'l108: loop {
																											'b117: {
																												if ((v606 == 0u32)) {
																													v615 = 34u32;
																													break 'b117;
																												} else {
																													v615 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v616 = if09143b51b7966d8(cx, fp.wrapping_add(6144), v605, a0, v233, v615);
																												v618 = ceq_r(v616, splat(4294967295u32 as u32));
																												v619 = and_r(v605, v618);
																												v620 = any(&v619);
																												if v620 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v619)] as u32));
																													v623 = bsl_r(v619, splat(12u32 as u32), v607);
																													v624 = orr_r(v608, v619);
																													(v627, v628) = (v624, v623);
																													break 'b130;
																												} else {
																													(v627, v628) = (v608, v607);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v629 = bic_r(v605, v627);
																												v630 = any(&v629);
																												if v630 {
																													v632 = (((v174 as u64)) as *const i64).read_unaligned();
																													v633 = (v606 as i64);
																													i5efd22c8d47d109c(cx, fp.wrapping_add(6144), v629, a1, 2u32, splat64(v632 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v633 as u64), cat_w(v616, R([vdupq_n_u32(0); 1])));
																													v636 = i69997d8bffe2b82c(cx, fp.wrapping_add(6144), v629, a0, a1, v616, a3);
																													v638 = cne_r(v636, splat(4294967295u32 as u32));
																													v639 = and_r(v629, v638);
																													v640 = bsl_r(v639, v636, v628);
																													v641 = orr_r(v627, v639);
																													(v644, v645) = (v641, v640);
																													break 'b137;
																												} else {
																													(v644, v645) = (v627, v628);
																													break 'b137;
																												}
																											}
																											v646 = bic_r(v605, v644);
																											v647 = any(&v646);
																											if v647 {
																												v649 = v606.wrapping_add(1u32);
																												if v647 {
																													if ((v649 < 2u32)) {
																														(v605, v606, v607, v608) = (v646, v649, v645, v644);
																														continue 'l108;
																													} else {
																														(v369, v370, v371, v372) = (v425, v645, v644, v427);
																														break 'b79;
																													}
																												} else {
																													(v369, v370, v371, v372) = (v425, v645, v644, v427);
																													break 'b79;
																												}
																											} else {
																												(v369, v370, v371, v372) = (v425, v645, v644, v427);
																												break 'b79;
																											}
																										}
																									} else {
																										(v369, v370, v371, v372) = (v425, v428, v426, v427);
																										break 'b79;
																									}
																								} else {
																									(v369, v370, v371, v372) = (v425, v428, v426, v427);
																									break 'b79;
																								}
																							} else {
																								(v369, v370, v371, v372) = (v253, v381, v380, v235);
																								break 'b79;
																							}
																						} else {
																							(v369, v370, v371, v372) = (v253, v311, v312, v235);
																							break 'b79;
																						}
																					}
																					v373 = any(&v358);
																					if v373 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v358)] as u32));
																						v658 = bsl_r(v358, splat(13u32 as u32), v370);
																						v659 = orr_r(v371, v358);
																						(v295, v296, v297, v298) = (v369, v659, v372, v658);
																						break 'b64;
																					} else {
																						(v295, v296, v297, v298) = (v369, v371, v372, v370);
																						break 'b64;
																					}
																				} else {
																					(v295, v296, v297, v298) = (v253, v312, v235, v311);
																					break 'b64;
																				}
																			} else {
																				(v295, v296, v297, v298) = (v253, v285, v235, v284);
																				break 'b64;
																			}
																		}
																		v299 = bic_r(v255, v295);
																		v300 = bic_r(v299, v296);
																		v302 = bsl_r(v300, add_r(v297, splat((1i64 as i32) as u32)), v297);
																		(v268, v269, v270) = (v296, v302, v298);
																		break 'b56;
																	} else {
																		(v268, v269, v270) = (v234, v235, v236);
																		break 'b56;
																	}
																}
																v271 = bic_r(v246, v268);
																v272 = any(&v271);
																if v272 {
																	v662 = ic7cffc1bc0392afa(cx, fp.wrapping_add(6144), v271, a0, v199, v233);
																	(v232, v233, v234, v235, v236) = (v271, v662, v268, v269, v270);
																	continue 'l46;
																} else {
																	(v239, v240) = (v268, v270);
																	break 'b51;
																}
															} else {
																(v239, v240) = (v234, v236);
																break 'b51;
															}
														} else {
															(v239, v240) = (v234, v236);
															break 'b51;
														}
													}
													v241 = bic_r(v224, v239);
													v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
													v61 = v242;
													break 'b3;
												}
											} else {
												v61 = v223;
												break 'b3;
											}
										} else {
											v61 = v203;
											break 'b3;
										}
									} else {
										v61 = v195;
										break 'b3;
									}
								} else {
									v61 = v168;
									break 'b3;
								}
							} else {
								v61 = v159;
								break 'b3;
							}
						} else {
							v61 = v142;
							break 'b3;
						}
					} else {
						v61 = v125;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5e178780baf8034(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: R<2>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i3da52405010071fc(cx, fp.wrapping_add(18432), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i3da52405010071fc(cx, fp.wrapping_add(18432), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i3da52405010071fc(cx, fp.wrapping_add(18432), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i3da52405010071fc(cx, fp.wrapping_add(18432), v3, a0, v26);
	v28 = fla((fp as u64).wrapping_add(7168), 176);
	v29 = (fp as u64).wrapping_add(7168);
	v30 = (fp as u64).wrapping_add(26112);
	id57b81e3a6ecee75(cx, fp.wrapping_add(18432), v3, v13, v14, v17, v19, v21, v24, v27, v29.wrapping_sub(v30));
	v33 = fla((fp as u64).wrapping_add(12800), 176);
	cpyb((fp as u64).wrapping_add(12800).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia61e62d841b72e5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v44: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i1a24eaf414c40895(cx, fp.wrapping_add(27648), v2, a0, a1, a2, true, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i3da52405010071fc(cx, fp.wrapping_add(27648), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(27648), v2, v19, v16, v20.wrapping_sub(v21));
		v25 = (((v20.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v26 = (((v17 as u64)) as *const u32).read_unaligned();
		v27 = i3da52405010071fc(cx, fp.wrapping_add(27648), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v25.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
				v39 = (((v28 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v37 > v41)) {
					v48 = v37;
					break 'b6;
				} else {
					v48 = v41;
					break 'b6;
				}
			}
			v49 = (fp as u64).wrapping_add(25600);
			v50 = (fp as u64).wrapping_add(37376);
			i12390aa907de7a8b(cx, fp.wrapping_add(27648), v2, v11, v49.wrapping_sub(v50));
			v53 = (((v49 as u64)) as *const u32).read_unaligned();
			v54 = (fp as u64).wrapping_add(26368);
			i12390aa907de7a8b(cx, fp.wrapping_add(27648), v2, v11, v54.wrapping_sub(v50));
			v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v59 = v53.wrapping_add(v58);
			core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v61 = (((v28 as u64)) as *const u64).read_unaligned();
			v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v64 = v59.wrapping_mul(v63);
			if ((v48 > v64)) {
				v44 = v48;
				break 'b3;
			} else {
				v44 = v64;
				break 'b3;
			}
		}
	}
	return v44;
}

