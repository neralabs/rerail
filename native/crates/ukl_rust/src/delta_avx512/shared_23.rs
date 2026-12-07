//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i487b48b3038bbdc7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v336: u64;
	let mut v117: R<2>;
	let mut v327: u64;
	let mut v119: R<2>;
	let mut v330: u64;
	let mut v121: R<2>;
	let mut v333: u64;
	let mut v123: R<2>;
	let mut v338: u64;
	let mut v125: R<2>;
	let mut v329: u64;
	let mut v127: R<2>;
	let mut v332: u64;
	let mut v129: R<2>;
	let mut v335: u64;
	let mut v131: R<2>;
	let mut v328: u64;
	let mut v133: R<2>;
	let mut v331: u64;
	let mut v135: R<2>;
	let mut v334: u64;
	let mut v137: R<2>;
	let mut v337: u64;
	let mut v150: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v277: bool;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v279: R<1>;
	let mut v195: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v196: bool;
	let mut v315: u32;
	let mut v318: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v323: R<1>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words1(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ldg_u32_o(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v86, 1, v83, splat(0u32 as u32));
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = (fp as u64).wrapping_add(10240);
			v97 = (fp as u64).wrapping_add(31232);
			i5061f00e444a0ac2(cx, fp.wrapping_add(20480), v93, a0, a1, a3, a2, a5, v47, v96.wrapping_sub(v97));
			v101 = ceq_r(v53, splat(4294967295u32 as u32));
			v102 = bic_r(v93, v101);
			v105 = bsl_w(v102, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v53, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v106 = add_r(v49, splat(420u32 as u32));
			v109 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v106), 1);
			v110 = cat_w(v109, R([vdupq_n_u32(0); 1]));
			v112 = eq64(v110, splat64(0u64 as u64));
			v113 = and_r(v93, v112);
			v114 = bsl_w(v113, splat64(1u64 as u64), v110);
			v115 = fla((fp as u64).wrapping_add(14848), 4);
			v336 = (fp as u64).wrapping_add(14848);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v117 = fla((fp as u64).wrapping_add(15104), 4);
			v327 = (fp as u64).wrapping_add(15104);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v119 = fla((fp as u64).wrapping_add(15360), 4);
			v330 = (fp as u64).wrapping_add(15360);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v121 = fla((fp as u64).wrapping_add(15616), 4);
			v333 = (fp as u64).wrapping_add(15616);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v123 = fla((fp as u64).wrapping_add(16128), 4);
			v338 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v125 = fla((fp as u64).wrapping_add(16384), 4);
			v329 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v127 = fla((fp as u64).wrapping_add(16640), 4);
			v332 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v129 = fla((fp as u64).wrapping_add(16896), 4);
			v335 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(17152), 4);
			v328 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(17408), 4);
			v331 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(17664), 4);
			v334 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(17920), 4);
			v337 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				i63b87a5aa3bf398e(cx, fp.wrapping_add(20480), v93, a2, v49, a6, a5);
				v150 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v144 = fla((fp as u64).wrapping_add(10240), 64);
					v145 = i09d29b0c6abad1c1(cx, fp.wrapping_add(20480), v93, splat64(a0 as u64), v144, v105, splat(0u32 as u32), v327, v328, splat64(a2 as u64), false, v329);
					v146 = v145;
					v147 = and_r(v93, v146);
					v148 = any(&v147);
					if v148 {
						v178 = i09d29b0c6abad1c1(cx, fp.wrapping_add(20480), v147, splat64(a0 as u64), v144, v105, splat(1u32 as u32), v330, v331, splat64(a2 as u64), false, v332);
						v179 = bsl_r(v147, v178, v145);
						v182 = v179;
						break 'b12;
					} else {
						v182 = v145;
						break 'b12;
					}
				}
				'b20: {
					v183 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
					v186 = orr_r(v183, ceq_r(v182, R([vdupq_n_u32(0); 1])));
					v187 = and_r(v93, v186);
					v188 = bic_r(v93, v186);
					v189 = any(&v187);
					if v189 {
						ibde336be5ab60440(cx, fp.wrapping_add(20480), v187, a2, v49);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v187, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v187, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v195 = 3u32;
						break 'b20;
					} else {
						v195 = v32;
						break 'b20;
					}
				}
				v196 = any(&v188);
				if v196 {
					'b30: {
						v198 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v199 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v200 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v201 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v202 = clt_r(v198, v200);
						v203 = ceq_r(v198, v200);
						v207 = orr_r(v202, and_r(v203, lt64(v199, v201)));
						v208 = bic_r(v188, v207);
						v209 = bsl_r(v208, splat(0u32 as u32), splat(1u32 as u32));
						v210 = and_r(v188, v207);
						v211 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v212 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v213 = bsl_w(v208, v212, v211);
						v214 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v215 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v216 = bsl_r(v208, v215, v214);
						v218 = bsl_r(v188, bsl_r(v208, splat(1u32 as u32), splat(2u32 as u32)), splat(v195 as u32));
						v219 = ceq_r(v69, splat(2u32 as u32));
						v220 = v219;
						v221 = bic_r(v188, v220);
						v222 = any(&v221);
						if v222 {
							v225 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v227 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(20480), v221, shr64(v225, (16u64 as u32) % 64), v114);
							v229 = bsl_r(v221, ge64(v227, splat64(250u64 as u64)), v219);
							v232 = v229;
							break 'b30;
						} else {
							v232 = v219;
							break 'b30;
						}
					}
					'b33: {
						v233 = v232;
						v234 = and_r(v188, v233);
						v235 = any(&v234);
						if v235 {
							v239 = idb02c461cb00e207(cx, fp.wrapping_add(20480), v234, splat64(a0 as u64), v144, v105, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v240 = bsl_r(v234, v239, v232);
							v243 = v240;
							break 'b33;
						} else {
							v243 = v232;
							break 'b33;
						}
					}
					'b36: {
						v244 = v243;
						v245 = and_r(v188, v244);
						v246 = any(&v245);
						if v246 {
							v248 = i09d29b0c6abad1c1(cx, fp.wrapping_add(20480), v245, splat64(a0 as u64), v144, v105, splat(2u32 as u32), v333, v334, splat64(a2 as u64), false, v335);
							v249 = bsl_r(v245, v248, v243);
							v252 = v249;
							break 'b36;
						} else {
							v252 = v243;
							break 'b36;
						}
					}
					'b39: {
						v253 = v252;
						v254 = and_r(v188, v253);
						v255 = any(&v254);
						if v255 {
							v257 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v258 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v259 = clt_r(v257, v216);
							v260 = ceq_r(v257, v216);
							v264 = bsl_r(v254, orr_r(v259, and_r(v260, lt64(v258, v213))), v252);
							v267 = v264;
							break 'b39;
						} else {
							v267 = v252;
							break 'b39;
						}
					}
					v268 = v267;
					v269 = and_r(v188, v268);
					v270 = bsl_r(v269, splat(2u32 as u32), v209);
					v271 = bsl_r(v269, splat(5u32 as u32), v218);
					v272 = i09d29b0c6abad1c1(cx, fp.wrapping_add(20480), v188, splat64(a0 as u64), v144, v105, v270, v336, v337, splat64(a2 as u64), true, v338);
					v150 = v271;
					break 'b8;
				} else {
					v150 = splat(v195 as u32);
					break 'b8;
				}
			}
		}
		v151 = add_r(v49, splat(0u32 as u32));
		v153 = add64(splat64(a2 as u64), cat_w(v151, R([vdupq_n_u32(0); 1])));
		v154 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v151, 1, v93, shr64(v154, (16u64 as u32) % 64));
		v157 = add_r(v49, splat(8u32 as u32));
		v159 = add64(splat64(a2 as u64), cat_w(v157, R([vdupq_n_u32(0); 1])));
		v160 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v157, 1, v93, shr64(v160, (16u64 as u32) % 64));
		v163 = add_r(v49, splat(16u32 as u32));
		v165 = add64(splat64(a2 as u64), cat_w(v163, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v163); stj_u32(v93, v150, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v167 = add_r(v49, splat(20u32 as u32));
		v169 = add64(splat64(a2 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
		v170 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(16 * r)) }]);
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v167, 1, v93, v170);
		v172 = add_r(v47, splat(44u32 as u32));
		v174 = add64(splat64(a1 as u64), cat_w(v172, R([vdupq_n_u32(0); 1])));
		v175 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v172), 1);
		v176 = add_r(v47, splat(48u32 as u32));
		(v274, v275, v276) = (v93, 0u32, v176);
		'l11: loop {
			'b19: {
				v277 = any(&v274);
				if v277 {
					v292 = add_r(v47, splat(24u32 as u32));
					v295 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v274, v292), 1);
					v297 = clt_r(splat(v275 as u32), v295);
					v298 = and_r(v274, v297);
					v299 = any(&v298);
					if v299 {
						v302 = add_r(v276, splat(8u32 as u32));
						v305 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v298, v302), 1);
						v310 = bsl_r(v298, add_r(v276, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v305)))), v276);
						v311 = bic_r(v298, v92);
						v312 = any(&v311);
						if v312 {
							v315 = v275.wrapping_add(1u32);
							(v274, v275, v276) = (v311, v315, v310);
							continue 'l11;
						} else {
							v279 = v310;
							break 'b19;
						}
					} else {
						v279 = v276;
						break 'b19;
					}
				} else {
					v279 = v276;
					break 'b19;
				}
			}
			'b27: {
				v280 = add_r(v279, splat(12u32 as u32));
				v282 = add64(splat64(a1 as u64), cat_w(v280, R([vdupq_n_u32(0); 1])));
				v283 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v280), 1);
				v284 = and_r(v283, splat(16777216u32 as u32));
				v285 = add_r(v49, splat(24u32 as u32));
				v286 = i4bb52d59dbaab6ea(cx, fp.wrapping_add(20480), v93, a0, a1, v61, v65, v47, a2, v285, true);
				v288 = cne_r(v286, splat(0u32 as u32));
				v289 = and_r(v93, v288);
				v290 = any(&v289);
				if v290 {
					v318 = i4bb52d59dbaab6ea(cx, fp.wrapping_add(20480), v289, a0, a1, v61, v65, v47, a2, v285, false);
					{ let i = words1(v163); stj_u32(v289, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words1(v172); stj_u32(v93, v175, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v323 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v280), 1);
			{ let i = words1(v280); stj_u32(v93, orr_r(v323, v284), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48df6d360b9d4efc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = icf4e1a1928d3c175(cx, fp.wrapping_add(14848), v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i495b9d830f5acc4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: u64;
	let mut v70: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v72: R<1>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49712db1157412be(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<1>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<1>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v407: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v208: R<1>;
	let mut v419: u64;
	let mut v421: R<1>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v224: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v225: R<2>;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v301: u32;
	let mut v243: u32;
	let mut v251: u32;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v253: u64;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v269: u32;
	let mut v277: u32;
	let mut v312: u32;
	let mut v313: u32;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v291: u32;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(44544);
	ic086693179f2f1dc(cx, fp.wrapping_add(27648), v14, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(8704), 176);
	v76 = (l64(v75)[first(&v14) & 15] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = if762121b01fc084b(cx, fp.wrapping_add(27648), v14, a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = id2ad57e00e046617(cx, fp.wrapping_add(27648), v14, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v69) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words1(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 15] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v14, v71, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v14, v71, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v186 = mul_r(splat(4u32 as u32), v166);
								v191 = ld_u32((0u64.wrapping_add((v185 as u64)).wrapping_add((v145 as u64))) as *const u8, ix_on(v169, v186), 1);
								v193 = bsl_r(v169, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v224 = 0u32;
										'l34: loop {
											v225 = fla((fp as u64).wrapping_add(34560), 32);
											v227 = ((v224 as u64)).wrapping_mul(8u64);
											v228 = add64(v225, splat64(v227 as u64));
											v230 = ifd25853bdc49a619(cx, fp.wrapping_add(36352), v198, v145, v166, v202.wrapping_add(v224));
											stj_u64(v198, v230, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v227 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v243 = v224.wrapping_add(1u32);
												if v199 {
													if ((v243 < 4u32)) {
														v224 = v243;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v233 = fla((fp as u64).wrapping_add(34560), 32);
									v234 = i47fcdf996b38e6ef(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v203);
									v235 = bsl_r(v198, v234, splat(if false { u32::MAX } else { 0 }));
									v236 = (fp as u64).wrapping_add(21008);
									v237 = (((v236 as u64)) as *const u32).read_unaligned();
									v238 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v251 = 0u32;
										'l45: loop {
											v253 = ((v251 as u64)).wrapping_mul(8u64);
											v254 = add64(v233, splat64(v253 as u64));
											v256 = ifd25853bdc49a619(cx, fp.wrapping_add(36352), v198, v145, v166, v237.wrapping_add(v251));
											stj_u64(v198, v256, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v253 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v269 = v251.wrapping_add(1u32);
												if v199 {
													if ((v269 < 4u32)) {
														v251 = v269;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v259 = i47fcdf996b38e6ef(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v238);
									v261 = bsl_r(v198, and_r(v259, v235), splat(if false { u32::MAX } else { 0 }));
									v262 = (fp as u64).wrapping_add(21012);
									v263 = (((v262 as u64)) as *const u32).read_unaligned();
									v264 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v277 = 0u32;
										'l58: loop {
											v279 = ((v277 as u64)).wrapping_mul(8u64);
											v280 = add64(v233, splat64(v279 as u64));
											v282 = ifd25853bdc49a619(cx, fp.wrapping_add(36352), v198, v145, v166, v263.wrapping_add(v277));
											stj_u64(v198, v282, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v279 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v291 = v277.wrapping_add(1u32);
												if v199 {
													if ((v291 < 4u32)) {
														v277 = v291;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v285 = i47fcdf996b38e6ef(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v264);
								v287 = bsl_r(v198, and_r(v285, v261), splat(if false { u32::MAX } else { 0 }));
								v208 = v287;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = v208;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(26112);
							v213 = (fp as u64).wrapping_add(30720);
							i9098b59116e3a2de(cx, fp.wrapping_add(27648), v14, v211, a30, a31, a27, v212.wrapping_sub(v213));
							v218 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 1])));
							v219 = bic_r(v14, v218);
							v221 = i4374342fc72ace2b(cx, fp.wrapping_add(27648), v14, bsl_r(v219, splat(4294967295u32 as u32), v166), a30, a31, a27);
							if ((v221 < v163)) {
								v301 = v221;
								break 'b42;
							} else {
								v301 = v163;
								break 'b42;
							}
						}
						'b55: {
							v302 = and_r(v14, v209);
							v303 = any(&v302);
							if v303 {
								v305 = fla((fp as u64).wrapping_add(25096), 12);
								v306 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v307 = R([{ let r = 0usize; vshlq_u32(v306.0[r], vdupq_n_s32(-3)) }]);
								v310 = v307;
								break 'b55;
							} else {
								v310 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v312 = i761eaf2154378788(cx, fp.wrapping_add(27648), v14, bsl_r(v210, splat(0u32 as u32), v310), a30, a31, a27);
							v313 = v164.wrapping_add(v312);
							if v303 {
								v315 = fla((fp as u64).wrapping_add(26112), 8);
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v165, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v148 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = ifd25853bdc49a619(cx, fp.wrapping_add(27648), v302, v145, v166, v325);
								{ let i = words1(v321); stj_u64(v302, v326, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v148 as u64), cat_w(v331, R([vdupq_n_u32(0); 1])));
								v334 = fla((fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words1(v331); stj_u64(v302, cat_w(v335, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v148 as u64), cat_w(v340, R([vdupq_n_u32(0); 1])));
								v343 = fla((fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words1(v340); stj_u64(v302, cat_w(v344, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v148 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
								v352 = fla((fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words1(v349); stj_u64(v302, cat_w(v353, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v148 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
								v361 = fla((fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words1(v358); stj_u64(v302, cat_w(v362, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v148 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
								v370 = fla((fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words1(v367); stj_u64(v302, cat_w(v371, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v148 as u64), cat_w(v376, R([vdupq_n_u32(0); 1])));
								v379 = fla((fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words1(v376); stj_u64(v302, cat_w(v380, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v148 as u64), cat_w(v385, R([vdupq_n_u32(0); 1])));
								v388 = fla((fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words1(v385); stj_u64(v302, cat_w(v389, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v165, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v162.wrapping_add(a31);
							if v397 {
								if ((v399 < v159)) {
									(v162, v163, v164, v165) = (v399, v301, v313, v396);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v301, v396, v313);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v301, v396, v313);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v301, v396, v313);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v407 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = ib5053ce2072de78e(cx, fp.wrapping_add(27648), v179, v145, v172, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v148.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v424 = v148.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v427 = v148.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4983ff823be52e26(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ie18e8bd154b0b15b(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = id1f6c4404291d42d(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i498f43bd046d3477(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v73: bool;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v81: R<1>;
	let mut v92: bool;
	let mut v237: bool;
	let mut v87: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v109: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v245: R<1>;
	let mut v256: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v251: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v264: R<1>;
	let mut v275: bool;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v270: u32;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v300: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v285: R<1>;
	let mut v289: R<1>;
	let mut v309: R<1>;
	let mut v310: u32;
	let mut v153: bool;
	let mut v306: u32;
	let mut v311: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v339: R<1>;
	let mut v340: u32;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v321: R<2>;
	let mut v323: u64;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v341: bool;
	let mut v178: u32;
	let mut v336: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: u32;
	let mut v361: R<1>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v343: R<1>;
	let mut v351: R<1>;
	let mut v371: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32_o(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32_o(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = i34451a7278878ad4(cx, fp.wrapping_add(17408), v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i2f225670a87e8256(cx, fp.wrapping_add(17408), v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words1(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words1(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v94, 1, v66, v31);
						v98 = add_r(v58, splat(4u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v98, 1, v66, splat(a2 as u32));
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = i34451a7278878ad4(cx, fp.wrapping_add(17408), v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words1(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words1(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words1(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													ib066ee683a53d67d(cx, fp.wrapping_add(17408), v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								i4bd09bf1fd30154d(cx, fp.wrapping_add(17408), v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 15] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					v200 = (fp as u64).wrapping_add(8448);
					v201 = (fp as u64).wrapping_add(33280);
					i3c1b79316a637309(cx, fp.wrapping_add(17408), v52, a0, v200.wrapping_sub(v201));
					break 'b15;
				} else {
					v205 = (fp as u64).wrapping_add(8448);
					v206 = (fp as u64).wrapping_add(33280);
					ie8013e8ca1aa963c(cx, fp.wrapping_add(17408), v52, v191, v205.wrapping_sub(v206));
					break 'b15;
				}
			}
			v211 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v213 = cgt_r(v211, splat(1u32 as u32));
			v214 = bic_r(v52, v213);
			v215 = bsl_r(v214, splat(1u32 as u32), v211);
			v216 = i34451a7278878ad4(cx, fp.wrapping_add(17408), v52, a3, 1u32, 112u32, 8u32);
			v217 = mul_r(splat(136u32 as u32), v35);
			v218 = i2f225670a87e8256(cx, fp.wrapping_add(17408), v52, a3, 1u32, v217, 8u32);
			v219 = mul_r(splat(200u32 as u32), v215);
			v220 = i2f225670a87e8256(cx, fp.wrapping_add(17408), v52, a3, 1u32, v219, 8u32);
			v221 = ceq_r(v216, splat(4294967295u32 as u32));
			v223 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v226 = orr_r(v223, ceq_r(v220, splat(4294967295u32 as u32)));
			v227 = and_r(v52, v226);
			v228 = bsl_r(v227, splat(4294967295u32 as u32), v51);
			v229 = orr_r(v50, v227);
			v230 = bic_r(v52, v229);
			v231 = any(&v230);
			if v231 {
				(v235, v236) = (v230, 0u32);
				'l23: loop {
					'b35: {
						v237 = any(&v235);
						if v237 {
							v240 = splat(if ((v236 < 112u32)) { u32::MAX } else { 0 });
							v241 = and_r(v235, v240);
							v242 = any(&v241);
							if v242 {
								v245 = add_r(v216, splat(v236 as u32));
								{ let i = words1(v245); stj_u32(v241, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v242 {
									v251 = v236.wrapping_add(4u32);
									(v235, v236) = (v241, v251);
									continue 'l23;
								} else {
									(v254, v255) = (v230, 0u32);
									break 'b35;
								}
							} else {
								(v254, v255) = (v230, 0u32);
								break 'b35;
							}
						} else {
							(v254, v255) = (v230, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v256 = any(&v254);
							if v256 {
								v259 = clt_r(splat(v255 as u32), v217);
								v260 = and_r(v254, v259);
								v261 = any(&v260);
								if v261 {
									v264 = add_r(v218, splat(v255 as u32));
									{ let i = words1(v264); stj_u32(v260, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v261 {
										v270 = v255.wrapping_add(4u32);
										(v254, v255) = (v260, v270);
										continue 'l35;
									} else {
										(v273, v274) = (v230, 0u32);
										break 'b47;
									}
								} else {
									(v273, v274) = (v230, 0u32);
									break 'b47;
								}
							} else {
								(v273, v274) = (v230, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v275 = any(&v273);
								if v275 {
									v295 = clt_r(splat(v274 as u32), v219);
									v296 = and_r(v273, v295);
									v297 = any(&v296);
									if v297 {
										v300 = add_r(v220, splat(v274 as u32));
										{ let i = words1(v300); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v297 {
											v306 = v274.wrapping_add(4u32);
											(v273, v274) = (v296, v306);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v278 = clt_r(v31, splat(8u32 as u32));
							v279 = bic_r(v230, v278);
							v280 = bsl_r(v279, splat(8u32 as u32), v31);
							v281 = add_r(v216, splat(0u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v281, 1, v230, v31);
							v285 = add_r(v216, splat(4u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v285, 1, v230, splat(a2 as u32));
							v289 = add_r(v216, splat(8u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v289, 1, v230, v280);
							(v309, v310) = (v230, 0u32);
							'l66: loop {
								'b78: {
									v311 = any(&v309);
									if v311 {
										v314 = clt_r(splat(v310 as u32), v280);
										v315 = and_r(v309, v314);
										v316 = any(&v315);
										if v316 {
											v321 = add64(add64(splat64(a1 as u64), cat_w(v216, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v323 = (2u32.wrapping_mul(v310) as u64);
											v324 = add64(v321, splat64(v323 as u64));
											v325 = lda_u64(v28, v315);
											v329 = lda_u8(add64(v325, splat64(((48u32.wrapping_add(v310) as u64)) as u64)), v315);
											{ let i = words1(v216); stj_u16(v315, v329, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v323 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v332 = bic_r(v315, v229);
											v333 = any(&v332);
											if v333 {
												v336 = v310.wrapping_add(1u32);
												(v309, v310) = (v332, v336);
												continue 'l66;
											} else {
												(v339, v340) = (v230, 0u32);
												break 'b78;
											}
										} else {
											(v339, v340) = (v230, 0u32);
											break 'b78;
										}
									} else {
										(v339, v340) = (v230, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v341 = any(&v339);
										if v341 {
											v354 = clt_r(splat(v340 as u32), v211);
											v355 = and_r(v339, v354);
											v356 = any(&v355);
											if v356 {
												v359 = v340.wrapping_mul(200u32);
												v361 = add_r(add_r(v220, splat(v359 as u32)), splat(0u32 as u32));
												v363 = add64(splat64(a1 as u64), cat_w(v361, R([vdupq_n_u32(0); 1])));
												v364 = lda_u64(v28, v355);
												v365 = i569017fa3d5ea84c(cx, fp.wrapping_add(17408), v355, v364, splat(v340 as u32));
												{ let i = words1(v361); stj_u32(v355, v365, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v367 = bic_r(v355, v229);
												v368 = any(&v367);
												if v368 {
													v371 = v340.wrapping_add(1u32);
													(v339, v340) = (v367, v371);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v343 = add_r(v216, splat(12u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v343, 1, v230, v211);
									i4bd09bf1fd30154d(cx, fp.wrapping_add(17408), v230, a1, add_r(v216, splat(32u32 as u32)), v218, v31, 8u32);
									i4bd09bf1fd30154d(cx, fp.wrapping_add(17408), v230, a1, add_r(v216, splat(40u32 as u32)), v220, v211, 8u32);
									v351 = bsl_r(v230, v216, v228);
									v198 = v351;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v228;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a5636317cc90fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = ie731e40df5218d6f(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = i3b4551d7e49f431e(cx, fp.wrapping_add(27648), v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i29369892e02e8675(cx, fp.wrapping_add(13824), v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49c8a6a7470739b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> i64 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: i64;
	v0 = k;
	v5 = id1ff562ecac8fd0c(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	ib53f3e6dc353d263(cx, fp.wrapping_add(9728), v0, a0, v5, v6.wrapping_sub(v7));
	v10 = ib9834cd95bba65e3(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v10;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49d6483940abcc4d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v120: R<1>;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: u32;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v276: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v301: bool;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v446: u32;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v364: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v320: u32;
	let mut v323: R<2>;
	let mut v372: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v475: u32;
	let mut v476: u64;
	let mut v477: u64;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v496: R<1>;
	let mut v502: R<1>;
	let mut v508: R<1>;
	let mut v514: R<1>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v522: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v407: R<1>;
	let mut v408: u32;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v374: R<1>;
	let mut v377: R<2>;
	let mut v386: R<1>;
	let mut v409: bool;
	let mut v405: R<1>;
	let mut v543: R<1>;
	let mut v545: R<2>;
	let mut v550: R<1>;
	let mut v556: R<1>;
	let mut v573: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v581: R<1>;
	let mut v582: u32;
	let mut v400: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v561: u32;
	let mut v562: u64;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v583: bool;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v411: R<1>;
	let mut v414: R<2>;
	let mut v571: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v435: u32;
	let mut v595: R<2>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v601: u32;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v617: R<2>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v628: u32;
	let mut v629: u64;
	let mut v630: R<2>;
	let mut v631: u64;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v654: u32;
	let mut v655: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v659: u32;
	v14 = k;
	v57 = 0u32;
	v75 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3 as u64)) as *const u32).read_unaligned();
	v79 = (fp as u64).wrapping_add(7936);
	v80 = (fp as u64).wrapping_add(50176);
	ic086693179f2f1dc(cx, fp.wrapping_add(33280), v14, v79.wrapping_sub(v80));
	v83 = fla((fp as u64).wrapping_add(7936), 176);
	v84 = (l64(v83)[first(&v14) & 15] as u64);
	core::ptr::copy((v84 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	v86 = if762121b01fc084b(cx, fp.wrapping_add(33280), v14, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v90 = id2ad57e00e046617(cx, fp.wrapping_add(33280), v14, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v77) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v107 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v108 = (v107 != 0u32);
			if v108 {
				v115 = v108;
				break 'b5;
			} else {
				v112 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v113 = (v112 != 0u32);
				v115 = v113;
				break 'b5;
			}
		}
		if v115 {
			return ;
		} else {
			v120 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(16u32) as u32), a28);
			v125 = (((v104.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v120, splat(v125 as u32));
			v128 = and_r(v14, v127);
			v129 = bic_r(v14, v128);
			v130 = any(&v129);
			if v130 {
				v133 = (((v94.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v133);
				v136 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v136);
				v139 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v139);
				v142 = (((v94.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v143 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v142);
				v145 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v146 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v145);
				v148 = (((v94.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v149 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v148);
				v150 = v146.wrapping_add(324u64);
				v151 = (((v150 as u64)) as *const u32).read_unaligned();
				v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), v120), splat(3u32 as u32))));
				v158 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v129, v155), 1);
				v161 = cne_r(R([{ let r = 0usize; vshlq_u32(v158.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v162 = and_r(v129, v161);
				v163 = orr_r(v128, v162);
				v164 = bic_r(v129, v163);
				v165 = any(&v164);
				if v165 {
					v168 = (((v97 as u64)) as *const u32).read_unaligned();
					v170 = (((v97.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v171 = id4ba4ad76c7e3da9(cx, fp.wrapping_add(33280), v164, v134, v143, v146, v120, v168);
					v172 = ia437266e32228d99(cx, fp.wrapping_add(33280), v164, v134, v143, v146, v120, v168, v170);
					v173 = cne_r(v172, splat(4294967295u32 as u32));
					v175 = and_r(v173, cne_r(v172, splat(4294967294u32 as u32)));
					v177 = and_r(v175, cne_r(v172, splat(4294967293u32 as u32)));
					v181 = ceq_r(and_r(v177, cne_r(v172, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v182 = and_r(v164, v181);
					v183 = orr_r(v163, v182);
					v184 = bic_r(v164, v183);
					v185 = any(&v184);
					if v185 {
						'b18: {
							v188 = (((v150 as u64)) as *const u32).read_unaligned();
							v192 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v188 as u32), v120), splat(0u32 as u32))));
							v195 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v184, v192), 1);
							v196 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(33280), v184, v134, v195, v168);
							v197 = and_r(v158, splat(268435455u32 as u32));
							v198 = add_r(v196, splat(8u32 as u32));
							v201 = ldg_u32_o((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v184, v198), 1);
							v202 = v94.wrapping_add(56u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v184, v79, v203);
							v205 = v94.wrapping_add(60u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v184, v79, v206);
							v209 = (((v94.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v184, v79, v209);
							v211 = (fp as u64).wrapping_add(23552);
							v212 = (fp as u64).wrapping_add(36864);
							i27403fcc039bc34a(cx, fp.wrapping_add(33280), v184, v94, v204, v207, 5u32, v170, 2u32, v210, v211.wrapping_sub(v212));
							v215 = fla((fp as u64).wrapping_add(23552), 56);
							v216 = (l64(v215)[first(&v184) & 15] as u64);
							core::ptr::copy((v216 as u64) as *const u8, (v211 as u64) as *mut u8, 56);
							v219 = (((v211.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v221 = add_r(splat(v170.wrapping_mul(8u32) as u32), v172);
							v223 = (((v143.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
							v229 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v184, v226), 1);
							v230 = cne_r(v229, splat(0u32 as u32));
							v231 = i860427cd393c593f(cx, fp.wrapping_add(33280), v184, splat64(v134 as u64), v143, v146, v120, v168);
							v233 = cne_r(v231, splat(4294967295u32 as u32));
							v234 = and_r(v184, v233);
							v235 = any(&v234);
							if v235 {
								v238 = i05ecd04d2802cdaf(cx, fp.wrapping_add(33280), v234, v79, v134, v137, v140, v143, v211, v146, v149, v120, v168, v170);
								v240 = ceq_r(v238, splat(4294967295u32 as u32));
								v241 = and_r(v234, v240);
								v242 = orr_r(v183, v241);
								v243 = bic_r(v234, v242);
								v244 = any(&v243);
								if v244 {
									'b24: {
										v251 = mul_r(splat(4u32 as u32), v238);
										v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(2u32 as u32))));
										v257 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v243, v254), 1);
										v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
										v261 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(1u32 as u32))));
										v264 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v243, v261), 1);
										v267 = add64(v258, sx64(v264));
										v268 = cne_r(v197, splat(268435455u32 as u32));
										v271 = and_r(v268, cne_r(v197, splat(268435454u32 as u32)));
										v272 = and_r(v243, v271);
										v273 = any(&v272);
										if v273 {
											v276 = add_r(splat(5u32 as u32), v172);
											v280 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v276.0[r], v272.0[r]) }]);
											v281 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v272, v79, v280);
											(v299, v300) = (v272, 0u32);
											'l23: loop {
												'b35: {
													v301 = any(&v299);
													if v301 {
														v309 = clt_r(splat(v300 as u32), v201);
														v310 = and_r(v299, v309);
														v311 = any(&v310);
														if v311 {
															v314 = i473b2e2fb53a82e0(cx, fp.wrapping_add(33280), v310, v79, v134, v137, v140, v143, v211, v146, v120, v196, v300);
															ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v310, v281, v197, splat(v300 as u32), v314);
															v316 = bic_r(v310, v242);
															v317 = any(&v316);
															if v317 {
																v320 = v300.wrapping_add(1u32);
																(v299, v300) = (v316, v320);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v303 = bic_r(v272, v242);
													v304 = v230;
													v305 = and_r(v303, v304);
													v306 = any(&v305);
													if v306 {
														v323 = i159c420fa3320016(cx, fp.wrapping_add(33280), v305, v79, v134, v143, v211, v146, v120);
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v305, v281, v197, v201, v323);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v328 = eq64(v258, splat64((0i64 as i64) as u64));
												v329 = bic_r(v303, v328);
												v330 = bsl_r(v329, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v332 = lda_u64_o(add64(v281, splat64(600u64 as u64)), v303);
												sta_u32_o(add64(v281, add64(v332, cat_w(mul_r(splat(4u32 as u32), v197), R([vdupq_n_u32(0); 1])))), v303, v330);
												i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v303, v281, v197, v330);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v286 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(3u32 as u32))));
									v289 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v243, v286), 1);
									v290 = eq64(v258, v267);
									v293 = orr_r(v290, ceq_r(v289, splat(268435455u32 as u32)));
									v294 = and_r(v243, v293);
									v295 = orr_r(v242, v294);
									v296 = bic_r(v243, v295);
									v297 = any(&v296);
									if v297 {
										'b44: {
											v341 = i860427cd393c593f(cx, fp.wrapping_add(35328), v296, splat64(v134 as u64), v143, v146, v120, v168);
											v345 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v341), splat(4u32 as u32))));
											v348 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v296, v345), 1);
											v350 = add_r(splat(5u32 as u32), and_r(v348, splat(7)));
											v354 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v350.0[r], v296.0[r]) }]);
											v355 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v296, v79, v354);
											v357 = lt64s(splat64((0i64 as i64) as u64), v258);
											v358 = and_r(v296, v357);
											v359 = any(&v358);
											if v359 {
												(v370, v371) = (v358, 0u32);
												'l43: loop {
													'b57: {
														v372 = any(&v370);
														if v372 {
															v389 = clt_r(splat(v371 as u32), v201);
															v390 = and_r(v370, v389);
															v391 = any(&v390);
															if v391 {
																v394 = i473b2e2fb53a82e0(cx, fp.wrapping_add(33280), v390, v79, v134, v137, v140, v143, v211, v146, v120, v196, v371);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v390, v355, v289, splat(v371 as u32), v394);
																v396 = bic_r(v390, v295);
																v397 = any(&v396);
																if v397 {
																	v400 = v371.wrapping_add(1u32);
																	(v370, v371) = (v396, v400);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v374 = bic_r(v358, v295);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v374, v355, v289, v201, v258);
													v377 = lda_u64(add64(v355, splat64(600u64 as u64)), v374);
													sta_u32_o(add64(v355, add64(v377, cat_w(mul_r(splat(4u32 as u32), v289), R([vdupq_n_u32(0); 1])))), v374, splat((-1i64 as i32) as u32));
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v374, v355, v289, splat((-1i64 as i32) as u32));
													v386 = bsl_r(v374, add_r(v289, splat(1u32 as u32)), v289);
													v364 = v386;
													break 'b44;
												}
											} else {
												v364 = v289;
												break 'b44;
											}
										}
										'b59: {
											v366 = lt64s(splat64((0i64 as i64) as u64), v267);
											v367 = and_r(v296, v366);
											v368 = any(&v367);
											if v368 {
												(v407, v408) = (v367, 0u32);
												'l58: loop {
													'b72: {
														v409 = any(&v407);
														if v409 {
															v424 = clt_r(splat(v408 as u32), v201);
															v425 = and_r(v407, v424);
															v426 = any(&v425);
															if v426 {
																v429 = i473b2e2fb53a82e0(cx, fp.wrapping_add(33280), v425, v79, v134, v137, v140, v143, v211, v146, v120, v196, v408);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v425, v355, v364, splat(v408 as u32), v429);
																v431 = bic_r(v425, v295);
																v432 = any(&v431);
																if v432 {
																	v435 = v408.wrapping_add(1u32);
																	(v407, v408) = (v431, v435);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v411 = bic_r(v367, v295);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v411, v355, v364, v201, v267);
													v414 = lda_u64(add64(v355, splat64(600u64 as u64)), v411);
													sta_u32_o(add64(v355, add64(v414, cat_w(mul_r(splat(4u32 as u32), v364), R([vdupq_n_u32(0); 1])))), v411, splat((1i64 as i32) as u32));
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v411, v355, v364, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v405 = orr_r(v295, v296);
										v247 = v405;
										break 'b18;
									} else {
										v247 = v295;
										break 'b18;
									}
								} else {
									v247 = v242;
									break 'b18;
								}
							} else {
								v247 = v183;
								break 'b18;
							}
						}
						v248 = bic_r(v184, v247);
						v249 = any(&v248);
						if v249 {
							v439 = ceq_r(v197, splat(268435455u32 as u32));
							v440 = and_r(v248, v439);
							v441 = orr_r(v247, v440);
							v442 = bic_r(v248, v441);
							v443 = any(&v442);
							if v443 {
								'b38: {
									v446 = (((v150 as u64)) as *const u32).read_unaligned();
									v450 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v446 as u32), v120), splat(2u32 as u32))));
									v453 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v442, v450), 1);
									v455 = v453;
									v456 = id6376222f8be3444(cx, fp.wrapping_add(33280), v442, v134, v143, v146, v120, v168, v170);
									v457 = i11e9c61a341a591c(cx, fp.wrapping_add(33280), v442, v79, v134, v137, v140, v143, v211, v146, v149, v120, v196, v456, v168, v170);
									v459 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
									v460 = v459;
									v461 = and_r(v442, v460);
									v462 = any(&v461);
									if v462 {
										v465 = fla((fp as u64).wrapping_add(28160), 128);
										v466 = icbebdabb299ab8f8(cx, fp.wrapping_add(33280), v461, splat64(v79 as u64), splat64(v134 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v211 as u64), splat64(v146 as u64), v120, v196, v465);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v469 = v455;
									v471 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v469.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v472 = and_r(v442, v471);
									v473 = any(&v472);
									if v473 {
										'b60: {
											v475 = (((v202 as u64)) as *const u32).read_unaligned();
											v476 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v472, v79, v475);
											v477 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v79 as u64) as *const u8, (v477 as u64) as *mut u8, 176);
											v479 = mul_r(splat(8u32 as u32), v171);
											v482 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32))));
											v484 = add64(splat64(v143 as u64), cat_w(v482, R([vdupq_n_u32(0); 1])));
											v485 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v472, v482), 1);
											v486 = ic3400555c7563b12(cx, fp.wrapping_add(40960), v472, v477, v149, v457, v201, v485);
											v487 = mul_r(splat(8u32 as u32), v197);
											v490 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v490, 1, v472, v171);
											v496 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v496, 1, v472, v486);
											v502 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v502, 1, v472, splat(0u32 as u32));
											v508 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v508, 1, v472, splat(268435455u32 as u32));
											v514 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(4u32 as u32))));
											v516 = add64(splat64(v476 as u64), cat_w(v514, R([vdupq_n_u32(0); 1])));
											v517 = and_r(v472, v460);
											v518 = bic_r(v472, v460);
											v519 = any(&v517);
											if v519 {
												v526 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v517, v482), 1);
												v529 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32))));
												v532 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v517, v529), 1);
												v534 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(33280), v517, v79, v526, v486, sub_r(v532, splat(1u32 as u32)));
												v535 = lo::<1, 2>(v534);
												v538 = v535;
												break 'b60;
											} else {
												v538 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v514, 1, v472, bsl_r(v518, splat(0u32 as u32), v538));
											v543 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(5u32 as u32))));
											v545 = add64(splat64(v476 as u64), cat_w(v543, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v543, 1, v472, bsl_r(v518, splat(0u32 as u32), splat(1u32 as u32)));
											v550 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v550, 1, v472, splat(0u32 as u32));
											v556 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v556, 1, v472, splat(0u32 as u32));
											if v519 {
												v561 = (((v205 as u64)) as *const u32).read_unaligned();
												v562 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v517, v79, v561);
												v563 = fla((fp as u64).wrapping_add(28160), 128);
												v565 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v172.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
												i8b150a75d08b7910(cx, fp.wrapping_add(33280), v517, splat64(v79 as u64), splat64(v143 as u64), splat64(v211 as u64), splat64(v562 as u64), v172, v563, v201, splat(if false { u32::MAX } else { 0 }), orr_r(v565, add_r(v197, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v571 = orr_r(v441, v472);
										v522 = v571;
										break 'b54;
									} else {
										v522 = v441;
										break 'b54;
									}
								}
								v523 = bic_r(v442, v522);
								v524 = any(&v523);
								if v524 {
									v573 = add_r(splat(5u32 as u32), v172);
									v577 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v573.0[r], v523.0[r]) }]);
									v578 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v523, v79, v577);
									(v581, v582) = (v523, 0u32);
									'l69: loop {
										'b80: {
											v583 = any(&v581);
											if v583 {
												v590 = clt_r(splat(v582 as u32), v201);
												v591 = and_r(v581, v590);
												v592 = any(&v591);
												if v592 {
													v595 = i473b2e2fb53a82e0(cx, fp.wrapping_add(33280), v591, v79, v134, v137, v140, v143, v211, v146, v120, v196, v582);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v591, v578, v197, splat(v582 as u32), v595);
													v597 = bic_r(v591, v522);
													v598 = any(&v597);
													if v598 {
														v601 = v582.wrapping_add(1u32);
														(v581, v582) = (v597, v601);
														continue 'l69;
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
										'b85: {
											v585 = v230;
											v586 = and_r(v523, v585);
											v587 = any(&v586);
											if v587 {
												v607 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v457), splat(2u32 as u32))));
												v610 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v586, v607), 1);
												ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v586, v578, v197, v201, cat_w(sub_r(splat(4294967295u32 as u32), v610), R([vdupq_n_u32(0); 1])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v617 = lda_u64_o(add64(v578, splat64(600u64 as u64)), v523);
											sta_u32_o(add64(v578, add64(v617, cat_w(mul_r(splat(4u32 as u32), v197), R([vdupq_n_u32(0); 1])))), v523, v469);
											i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v523, v578, v197, v469);
											v625 = and_r(v523, v460);
											v626 = any(&v625);
											if v626 {
												v628 = (((v205 as u64)) as *const u32).read_unaligned();
												v629 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v625, v79, v628);
												v630 = fla((fp as u64).wrapping_add(28160), 128);
												v631 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v79 as u64) as *const u8, (v631 as u64) as *mut u8, 176);
												v636 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v171), splat(2u32 as u32))));
												v639 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v625, v636), 1);
												v640 = ic3400555c7563b12(cx, fp.wrapping_add(40960), v625, v631, v149, v457, v201, v639);
												v641 = cne_r(v640, splat(4294967295u32 as u32));
												v642 = R([{ let r = 0usize; vshlq_u32(v172.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
												i8b150a75d08b7910(cx, fp.wrapping_add(33280), v625, splat64(v79 as u64), splat64(v143 as u64), splat64(v211 as u64), splat64(v629 as u64), v172, v630, v201, v641, orr_r(v642, add_r(v197, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v650 = and_r(v459, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v469.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
										v651 = and_r(v523, v650);
										v652 = any(&v651);
										if v652 {
											v654 = (((v205 as u64)) as *const u32).read_unaligned();
											v655 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v651, v79, v654);
											v656 = (((v202 as u64)) as *const u32).read_unaligned();
											v657 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v651, v79, v656);
											v659 = (((v657.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i8426fd598ab6b13c(cx, fp.wrapping_add(33280), v651, splat64(v655 as u64), splat(v659 as u32), v172, v578, v197);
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

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a06e35ff1a96b67(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = add64(a0, splat64(184u64 as u64));
				v20 = lda_u64(v19, v0);
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v0);
				v26 = lda_u32_o(add64(v22, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v27 = ic9a7e615e60473cf(cx, fp.wrapping_add(10240), v0, v20, v26);
				v28 = ceq_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64(v21, v30);
					v41 = lda_u32_o(add64(v37, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v30);
					v45 = bsl_r(v30, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v41.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32)), v28);
					v48 = v45;
					break 'b6;
				} else {
					v48 = v28;
					break 'b6;
				}
			}
			v49 = v48;
			v50 = bic_r(v0, v49);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(v19, v50);
				v55 = id8b1a8ca46ccb34e(cx, fp.wrapping_add(10240), v50, v53, add64(a0, splat64(200u64 as u64)), v27);
				v57 = bsl_r(v50, cne_r(v55, splat(4294967295u32 as u32)), v48);
				v35 = v57;
				break 'b5;
			} else {
				v35 = v48;
				break 'b5;
			}
		} else {
			v33 = i6e46c02092e5a61f(cx, fp.wrapping_add(0), v0, v13, a1, a2);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a090cd922766322(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ic086693179f2f1dc(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i0ee279d87f083a91(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i861da499a9c61209(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				i158d074e7d95cfaa(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				ie3927277c30138c5(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				if68592e7a9fa4872(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a0c317ed7bcc2bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = ibb7a9856b295cb8b(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	ife9c4f19459aa930(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i68e35512911ef231(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v11;
}

