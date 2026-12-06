//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1880c774aec2962(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: u64;
	let mut v27: R<2>;
	let mut v339: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v333: u64;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v334: u64;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v335: u64;
	let mut v120: R<2>;
	let mut v336: u64;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v337: u64;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v212: R<1>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v343: u64;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v250: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v344: u64;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: R<2>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<2>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	'b3: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v20 = 0u64;
		v27 = fla((fp as u64).wrapping_add(11520), 4);
		v339 = (fp as u64).wrapping_add(11520);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(11776), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v31 = fla((fp as u64).wrapping_add(12032), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v33 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v35 = fla((fp as u64).wrapping_add(12544), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v37 = fla((fp as u64).wrapping_add(12800), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v39 = fla((fp as u64).wrapping_add(12928), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v41 = i38678610cf2e20f6(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v42 = fla((fp as u64).wrapping_add(13312), 4);
		v333 = (fp as u64).wrapping_add(13312);
		v43 = i2fef11881a104214(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v333);
		v44 = fla((fp as u64).wrapping_add(14080), 4);
		v334 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v46 = iea492c0e305916b9(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v334);
		v47 = add64(a1, splat64(16u64 as u64));
		v48 = lda_u64(v47, v4);
		v49 = add64(a1, splat64(56u64 as u64));
		v50 = lda_u32(v49, v4);
		v51 = add_r(v50, splat(1448u32 as u32));
		v52 = mul_r(splat(4u32 as u32), a2);
		v56 = lda_u32_o(add64(v48, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 1]))), v4);
		v57 = ceq_r(v56, v43);
		v58 = lda_u64(v47, v4);
		v59 = lda_u32(v49, v4);
		v64 = lda_u32_o(add64(v58, cat_w(add_r(add_r(v59, splat(1448u32 as u32)), v52), R([vdupq_n_u32(0); 1]))), v4);
		v66 = cne_r(v46, splat(4294967295u32 as u32));
		v67 = bic_r(v4, v66);
		v70 = ceq_r(v64, orr_r(v43, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v71 = lda_u64(v47, v4);
		v72 = lda_u32(v49, v4);
		v73 = add_r(v72, splat(936u32 as u32));
		v78 = lda_u64_o(add64(v71, cat_w(add_r(v73, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v4);
		v79 = i3303dd04c80112b6(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v80 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
		v81 = v80;
		v82 = and_r(v4, v81);
		v83 = any(&v82);
		if v83 {
			v85 = lda_u64(a1, v82);
			v86 = i9e4f5604c90ba127(cx, fp.wrapping_add(19456), v82, a0, a1, a2);
			v87 = iacdae931604f8811(cx, fp.wrapping_add(19456), v82, v85, v86);
			v88 = bsl_r(v82, v87, v80);
			v91 = v88;
			break 'b3;
		} else {
			v91 = v80;
			break 'b3;
		}
	}
	'b6: {
		v92 = v91;
		v93 = and_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v97 = v57;
			v98 = and_r(v93, v97);
			v99 = bic_r(v93, v97);
			v101 = lt64(v78, splat64(65536u64 as u64));
			v102 = bic_r(v98, v101);
			{ let v: R<2> = bsl_w(v99, splat64(65536u64 as u64), bsl_w(v102, splat64(65536u64 as u64), v78)); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v99, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v109 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			{ let v: R<2> = v109; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v111 = fla((fp as u64).wrapping_add(17920), 4);
			cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v93, 48);
			v115 = v93;
			break 'b6;
		} else {
			v115 = v15;
			break 'b6;
		}
	}
	v116 = bic_r(v4, v115);
	v117 = any(&v116);
	if v117 {
		'b11: {
			v119 = fla((fp as u64).wrapping_add(15360), 4);
			v335 = (fp as u64).wrapping_add(15360);
			v120 = fla((fp as u64).wrapping_add(15616), 4);
			v336 = (fp as u64).wrapping_add(15616);
			v121 = ia94aa0a3d16e6c9c(cx, fp.wrapping_add(19456), v116, a0, a1, a2, v335, v336);
			v122 = ceq_r(v121, splat(4294967295u32 as u32));
			v123 = v122;
			v124 = and_r(v116, v123);
			v125 = any(&v124);
			if v125 {
				v128 = lda_u64(a1, v124);
				v129 = ie6c50ee2c47e8d83(cx, fp.wrapping_add(19456), v124, a0, a1, a2);
				v130 = i38678610cf2e20f6(cx, fp.wrapping_add(19456), v124, a0, a1, a2);
				v131 = i367b1137230b68c8(cx, fp.wrapping_add(19456), v124, v128, v129, v130);
				v133 = bsl_r(v124, cne_r(v131, splat(4294967295u32 as u32)), v122);
				v136 = v133;
				break 'b11;
			} else {
				v136 = v122;
				break 'b11;
			}
		}
		v137 = v136;
		v138 = and_r(v116, v137);
		v139 = fla((fp as u64).wrapping_add(17920), 4);
		cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v138, 48);
		v141 = orr_r(v115, v138);
		v142 = bic_r(v116, v141);
		v143 = any(&v142);
		if v143 {
			'b16: {
				v145 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r))));
				v147 = cne_r(v145, splat(4294967295u32 as u32));
				v148 = and_r(v142, v147);
				v149 = bic_r(v142, v147);
				v150 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r))));
				v151 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r))));
				v152 = bsl_r(v149, v151, v150);
				v153 = fla((fp as u64).wrapping_add(13568), 4);
				v337 = (fp as u64).wrapping_add(13568);
				v154 = ic5d521cd2e1fa677(cx, fp.wrapping_add(19456), v142, v41, v43, v337);
				{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v156 = i2fd68d1bb845717c(cx, fp.wrapping_add(19456), v142, a0, v152, splat64(0u64 as u64), splat(0u32 as u32));
				{ let v: R<2> = v156; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v142, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v142, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v158 = and_r(v142, v66);
				v159 = bic_r(v142, v66);
				v160 = any(&v158);
				if v160 {
					v163 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r))));
					v164 = cat_w(v163, R([vdupq_n_u32(0); 1]));
					v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r))));
					v169 = orr_r(v154, shlv64(v164, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v165), R([vdupq_n_u32(0); 1]))), splat(63))));
					v170 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r))));
					v171 = add_r(v170, splat(1u32 as u32));
					v172 = add64(v27, splat64(1024u64 as u64));
					v173 = ieeac9ccc7c5ef045(cx, fp.wrapping_add(19456), v158, a0, v152, v169, v171, v339.wrapping_add(1024u64));
					v176 = v173;
					break 'b16;
				} else {
					v176 = splat64(v20 as u64);
					break 'b16;
				}
			}
			'b19: {
				v177 = any(&v159);
				if v177 {
					v179 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r))));
					v180 = add64(v27, splat64(1024u64 as u64));
					v181 = ieeac9ccc7c5ef045(cx, fp.wrapping_add(19456), v159, a0, v152, v154, v179, v339.wrapping_add(1024u64));
					v182 = bsl_w(v159, v181, v176);
					v185 = v182;
					break 'b19;
				} else {
					v185 = v176;
					break 'b19;
				}
			}
			'b24: {
				{ let v: R<2> = v185; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v142, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v142, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v187 = i3303dd04c80112b6(cx, fp.wrapping_add(19456), v142, a0, a1, a2);
				v189 = ceq_r(v187, R([vdupq_n_u32(0); 1]));
				v190 = and_r(v142, v189);
				v191 = any(&v190);
				if v191 {
					'b25: {
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v190, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v190, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v190, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v195 = v57;
						v196 = and_r(v190, v195);
						v197 = any(&v196);
						if v197 {
							v205 = lt64(v78, splat64(65536u64 as u64));
							v206 = bic_r(v196, v205);
							{ let v: R<2> = bsl_w(v206, splat64(65536u64 as u64), v78); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v196, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v196, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v196, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v212 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
					{ let v = orr_r(v212, splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v190, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v215 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					{ let v: R<2> = v215; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v190, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v190, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v190, 48);
					v218 = orr_r(v141, v190);
					v200 = v218;
					break 'b24;
				} else {
					v200 = v141;
					break 'b24;
				}
			}
			v201 = bic_r(v142, v200);
			v202 = any(&v201);
			if v202 {
				'b32: {
					v220 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v221 = fla((fp as u64).wrapping_add(16384), 4);
					v343 = (fp as u64).wrapping_add(16384);
					v222 = ic47e81ffe3ade5ea(cx, fp.wrapping_add(19456), v201, a0, a1, a2, v152, v43, v220, v343);
					v223 = v70;
					v224 = bic_r(v201, v223);
					{ let v: R<2> = bsl_w(v224, v222, v78); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v201, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v201, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v227 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r))));
					{ let v = bsl_r(v224, v227, splat(7u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v201, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(8 * r))));
					v232 = cne_r(v230, splat(0u32 as u32));
					v233 = and_r(v201, v232);
					v234 = any(&v233);
					if v234 {
						'b33: {
							v237 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v239 = lt64(splat64(65536u64 as u64), v237);
							v240 = and_r(v233, v239);
							v241 = any(&v240);
							if v241 {
								{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v240, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v240, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v250 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
						{ let v = orr_r(v250, splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v233, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v244 = and_r(v201, v66);
					v245 = any(&v244);
					if v245 {
						v256 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
						v257 = fla((fp as u64).wrapping_add(17152), 4);
						v344 = (fp as u64).wrapping_add(17152);
						v258 = i2fef11881a104214(cx, fp.wrapping_add(19456), v244, a0, a1, v46, v256, v344);
						v259 = lda_u64(v47, v244);
						v260 = lda_u32(v49, v244);
						v261 = add_r(v260, splat(1448u32 as u32));
						v266 = lda_u32_o(add64(v259, cat_w(add_r(v261, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 1]))), v244);
						v268 = ceq_r(v266, v258);
						v269 = and_r(v244, v268);
						v270 = any(&v269);
						if v270 {
							v285 = lda_u64(v47, v269);
							v286 = lda_u32(v49, v269);
							v287 = add_r(v286, splat(936u32 as u32));
							v292 = lda_u64_o(add64(v285, cat_w(add_r(v287, mul_r(splat(8u32 as u32), v46)), R([vdupq_n_u32(0); 1]))), v269);
							v294 = lt64(v292, splat64(65536u64 as u64));
							v295 = bic_r(v269, v294);
							v297 = bsl_w(v269, bsl_w(v295, splat64(65536u64 as u64), v292), splat64(65536u64 as u64));
							v273 = v297;
							break 'b38;
						} else {
							v273 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v273 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v274 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v275 = ge64(splat64(4294967295u64 as u64), v274);
					v278 = and_r(v275, ge64(splat64(4294967295u64 as u64), v273));
					v279 = and_r(v201, v278);
					v281 = shr64(mul64(v274, v273), (16u64 as u32) % 64);
					v282 = bic_r(v201, v279);
					v283 = any(&v282);
					if v283 {
						v301 = ge64(v274, v273);
						v302 = bic_r(v282, v301);
						v303 = bsl_w(v302, v273, v274);
						v304 = bsl_w(v302, v274, v273);
						v306 = if5da3d5a5da37f56(cx, fp.wrapping_add(20992), v282, shr64(v303, (16u64 as u32) % 64), v304);
						v307 = bsl_w(v282, v306, v281);
						v310 = v307;
						break 'b41;
					} else {
						v310 = v281;
						break 'b41;
					}
				}
				'b44: {
					{ let v: R<2> = v310; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v201, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v201, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(8 * r))));
					v314 = cne_r(v312, splat(0u32 as u32));
					v315 = bic_r(v201, v314);
					v316 = any(&v315);
					if v316 {
						v318 = i77316b09feb5fbb4(cx, fp.wrapping_add(19456), v315, a0, a1, a2, a3, v222);
						v319 = bsl_w(v315, v318, splat64(18446744073709551615u64 as u64));
						v322 = v319;
						break 'b44;
					} else {
						v322 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v324 = ne64(v322, splat64(18446744073709551615u64 as u64));
					v325 = and_r(v201, v324);
					v326 = any(&v325);
					if v326 {
						{ let v: R<2> = v322; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v325, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v325, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v201, 48);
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

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ad06c02f715a76(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v15: u32;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v36: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: i64;
	let mut v155: i64;
	let mut v156: i64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v238: u64;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: u32;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v273: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v32 = i6acd9b269943109b(cx, fp.wrapping_add(4096), v1, a0, a2);
		if v32 {
			v34 = i3981bf26d9705b60(cx, fp.wrapping_add(4096), v1, a0, a1, a2, a3);
			v40 = v34;
			break 'b3;
		} else {
			'b6: {
				v36 = ifad974beac024767(cx, fp.wrapping_add(5120), v1, a0, a2);
				if ((((v36 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v45, v46, v47) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v45, v46, v47) = (v1, v6, v15);
					break 'b6;
				}
			}
			v48 = any(&v45);
			if v48 {
				v50 = a0.wrapping_add(8u64);
				v51 = (((v50 as u64)) as *const u64).read_unaligned();
				v52 = a0.wrapping_add(40u64);
				v53 = (((v50 as u64)) as *const u64).read_unaligned();
				v54 = ibd0ad996606ab094(cx, fp.wrapping_add(5120), v45, v51, v52, v53, splat(a2 as u32));
				(v57, v58, v59, v60) = (v45, v54, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v61 = any(&v57);
						if v61 {
							v72 = cne_r(v58, splat(4294967295u32 as u32));
							v73 = and_r(v57, v72);
							v74 = any(&v73);
							if v74 {
								v77 = iac98dd85630c7184(cx, fp.wrapping_add(5120), v73, a0, v58);
								v82 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v77, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v83 = and_r(v73, v82);
								v85 = ceq_r(v59, splat(0u32 as u32));
								v86 = bic_r(v83, v85);
								v88 = bsl_r(v83, bsl_r(v86, v60, v58), v60);
								v90 = bsl_r(v83, add_r(v59, splat(1u32 as u32)), v59);
								v91 = bic_r(v73, v46);
								v92 = any(&v91);
								if v92 {
									v95 = id5f183d789cc9fac(cx, fp.wrapping_add(4096), v91, a0, a2, v58);
									(v57, v58, v59, v60) = (v91, v95, v90, v88);
									continue 'l9;
								} else {
									(v63, v64) = (v90, v88);
									break 'b14;
								}
							} else {
								(v63, v64) = (v59, v60);
								break 'b14;
							}
						} else {
							(v63, v64) = (v59, v60);
							break 'b14;
						}
					}
					'b19: {
						v65 = bic_r(v45, v46);
						v67 = cne_r(v63, splat(1u32 as u32));
						v68 = and_r(v65, v67);
						v69 = any(&v68);
						if v69 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v99 = bsl_r(v68, splat(5u32 as u32), splat(v47 as u32));
							v100 = orr_r(v46, v68);
							(v103, v104) = (v100, v99);
							break 'b19;
						} else {
							(v103, v104) = (v46, splat(v47 as u32));
							break 'b19;
						}
					}
					v105 = bic_r(v65, v103);
					v106 = any(&v105);
					if v106 {
						'b24: {
							v108 = i943ef61cd2956183(cx, fp.wrapping_add(4096), v105, a0, v64, 29u32);
							v110 = cne_r(v108, splat(4294967295u32 as u32));
							v111 = and_r(v105, v110);
							v112 = any(&v111);
							if v112 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v64)[last(&v111)] as u32));
								v116 = bsl_r(v111, splat(6u32 as u32), v104);
								v117 = orr_r(v103, v111);
								(v120, v121) = (v117, v116);
								break 'b24;
							} else {
								(v120, v121) = (v103, v104);
								break 'b24;
							}
						}
						v122 = bic_r(v105, v120);
						v123 = any(&v122);
						if v123 {
							'b29: {
								v125 = id18b5aa4b82b49ef(cx, fp.wrapping_add(4096), v122, a0, a2, 28u32);
								v127 = cne_r(v125, splat(4294967295u32 as u32));
								v128 = and_r(v122, v127);
								v129 = any(&v128);
								if v129 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v133 = bsl_r(v128, splat(7u32 as u32), v121);
									v134 = orr_r(v120, v128);
									(v137, v138) = (v134, v133);
									break 'b29;
								} else {
									(v137, v138) = (v120, v121);
									break 'b29;
								}
							}
							v139 = bic_r(v122, v137);
							v140 = any(&v139);
							if v140 {
								v142 = (fp as u64).wrapping_add(1792);
								v143 = i16cd419cf354d36d(cx, fp.wrapping_add(4096), v139, splat64(a0 as u64), v64, v142, splat64(a3 as u64));
								v145 = cne_r(v143, splat(4294967295u32 as u32));
								v146 = and_r(v139, v145);
								v147 = bsl_r(v146, v143, v138);
								v148 = orr_r(v137, v146);
								v149 = bic_r(v139, v148);
								v150 = any(&v149);
								if v150 {
									'b36: {
										v154 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
										v155 = (a2 as i64);
										v156 = (((v142 as u64)) as *const i64).read_unaligned();
										i5e350d6714fbcb56(cx, fp.wrapping_add(4096), v149, a1, 0u32, splat64(v154 as u64), splat64(v155 as u64), splat64(v156 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v158 = i943ef61cd2956183(cx, fp.wrapping_add(4096), v149, a0, v64, 30u32);
										v160 = cne_r(v158, splat(4294967295u32 as u32));
										v161 = and_r(v149, v160);
										v162 = any(&v161);
										if v162 {
											v165 = ia43282648a4679b9(cx, fp.wrapping_add(4096), v161, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v158, a3);
											v167 = cne_r(v165, splat(4294967295u32 as u32));
											v168 = and_r(v161, v167);
											v169 = bsl_r(v168, v165, v147);
											v170 = orr_r(v148, v168);
											(v173, v174) = (v170, v169);
											break 'b36;
										} else {
											(v173, v174) = (v148, v147);
											break 'b36;
										}
									}
									v175 = bic_r(v149, v173);
									v176 = any(&v175);
									if v176 {
										v178 = id18b5aa4b82b49ef(cx, fp.wrapping_add(4096), v175, a0, a2, 27u32);
										v180 = ceq_r(v178, splat(4294967295u32 as u32));
										v181 = and_r(v175, v180);
										v182 = bsl_r(v181, splat(4294967295u32 as u32), v174);
										v183 = orr_r(v173, v181);
										v184 = bic_r(v175, v183);
										v185 = any(&v184);
										if v185 {
											'b43: {
												v188 = iac98dd85630c7184(cx, fp.wrapping_add(5120), v184, a0, v178);
												v191 = cne_r(and_r(v188, splat(65535u32 as u32)), splat(23u32 as u32));
												v192 = and_r(v184, v191);
												v193 = any(&v192);
												if v193 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v178)[last(&v192)] as u32));
													v197 = bsl_r(v192, splat(8u32 as u32), v182);
													v198 = orr_r(v183, v192);
													(v201, v202) = (v198, v197);
													break 'b43;
												} else {
													(v201, v202) = (v183, v182);
													break 'b43;
												}
											}
											v203 = bic_r(v184, v201);
											v204 = any(&v203);
											if v204 {
												v206 = (((v50 as u64)) as *const u64).read_unaligned();
												v207 = (((v50 as u64)) as *const u64).read_unaligned();
												v208 = ibd0ad996606ab094(cx, fp.wrapping_add(5120), v203, v206, v52, v207, v178);
												(v211, v212, v213, v214, v215) = (v203, v208, v201, splat((0i64 as i32) as u32), v202);
												'l46: loop {
													'b51: {
														v216 = any(&v211);
														if v216 {
															v224 = cne_r(v212, splat(4294967295u32 as u32));
															v225 = and_r(v211, v224);
															v226 = any(&v225);
															if v226 {
																'b56: {
																	v229 = i6fe53a2d8ab74794(cx, fp.wrapping_add(4096), v225, a0, v212);
																	v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
																	v232 = and_r(v225, v231);
																	v233 = bic_r(v225, v232);
																	v234 = bic_r(v233, v213);
																	v235 = any(&v234);
																	if v235 {
																		v238 = (fp as u64).wrapping_add(3072);
																		v239 = i070665e7b46cad92(cx, fp.wrapping_add(4096), v234, a0, a1, splat(a2 as u32), v214, splat((-1i64 as i32) as u32), v212, v238, a3);
																		v241 = cne_r(v239, splat(4294967295u32 as u32));
																		v242 = and_r(v234, v241);
																		v243 = bsl_r(v242, v239, v215);
																		v244 = orr_r(v213, v242);
																		v245 = bic_r(v234, v244);
																		v246 = any(&v245);
																		if v246 {
																			'b61: {
																				v255 = (((v238 as u64)) as *const u32).read_unaligned();
																				if ((v255 != 4294967295u32)) {
																					v259 = (((v238 as u64)) as *const u32).read_unaligned();
																					v260 = iddd012e8cb4b8c40(cx, fp.wrapping_add(4096), v245, a0, a1, splat(a2 as u32), v214, splat(v259 as u32), a3);
																					v262 = cne_r(v260, splat(4294967295u32 as u32));
																					v263 = and_r(v245, v262);
																					v264 = bsl_r(v263, v260, v243);
																					v265 = orr_r(v244, v263);
																					v266 = bic_r(v245, v265);
																					(v269, v270, v271) = (v266, v265, v264);
																					break 'b61;
																				} else {
																					(v269, v270, v271) = (v245, v244, v243);
																					break 'b61;
																				}
																			}
																			v273 = bsl_r(v269, add_r(v214, splat((1i64 as i32) as u32)), v214);
																			(v249, v250, v251) = (v270, v273, v271);
																			break 'b56;
																		} else {
																			(v249, v250, v251) = (v244, v214, v243);
																			break 'b56;
																		}
																	} else {
																		(v249, v250, v251) = (v213, v214, v215);
																		break 'b56;
																	}
																}
																v252 = bic_r(v225, v249);
																v253 = any(&v252);
																if v253 {
																	v275 = i96cf57ecfb5f896a(cx, fp.wrapping_add(4096), v252, a0, v178, v212);
																	(v211, v212, v213, v214, v215) = (v252, v275, v249, v250, v251);
																	continue 'l46;
																} else {
																	(v218, v219) = (v249, v251);
																	break 'b51;
																}
															} else {
																(v218, v219) = (v213, v215);
																break 'b51;
															}
														} else {
															(v218, v219) = (v213, v215);
															break 'b51;
														}
													}
													v220 = bic_r(v203, v218);
													v221 = bsl_r(v220, splat(4294967295u32 as u32), v219);
													v40 = v221;
													break 'b3;
												}
											} else {
												v40 = v202;
												break 'b3;
											}
										} else {
											v40 = v182;
											break 'b3;
										}
									} else {
										v40 = v174;
										break 'b3;
									}
								} else {
									v40 = v147;
									break 'b3;
								}
							} else {
								v40 = v138;
								break 'b3;
							}
						} else {
							v40 = v121;
							break 'b3;
						}
					} else {
						v40 = v104;
						break 'b3;
					}
				}
			} else {
				v40 = splat(v47 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1b094e113362107(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<2>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(37376), v7);
	v59 = (fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(37376), v7, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(37376), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 176);
					v109 = fla((fp as u64).wrapping_add(25600), 176);
					i90b7576a0bb9576f(cx, fp.wrapping_add(37376), v105, v56, v70, v73);
					v111 = fla((fp as u64).wrapping_add(50176), 176);
					cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(50176), &v105, 176);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25600), &v105, 176);
					v114 = (fp as u64).wrapping_add(31232);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(37376), v105, v56, v116);
					v118 = (fp as u64).wrapping_add(37632);
					core::ptr::write_bytes((v118 as u64) as *mut u8, 0, 16);
					(((v118 as u64)) as *mut u64).write_unaligned(v117);
					v121 = (fp as u64).wrapping_add(37640);
					v123 = (((v117.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v121 as u64)) as *mut u32).write_unaligned(v123);
					v125 = (fp as u64).wrapping_add(38400);
					core::ptr::copy((v118 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
					v127 = (fp as u64).wrapping_add(31744);
					core::ptr::copy((v125 as u64) as *const u8, (v127 as u64) as *mut u8, 16);
					core::ptr::copy((v127 as u64) as *const u8, (v114 as u64) as *mut u8, 16);
					v130 = fla((fp as u64).wrapping_add(32256), 56);
					v131 = fla((fp as u64).wrapping_add(34048), 56);
					i6e30a0d749a0087a(cx, fp.wrapping_add(37376), v105, v108, v96);
					v133 = fla((fp as u64).wrapping_add(40960), 56);
					cpyb((fp as u64).wrapping_add(34048), (fp as u64).wrapping_add(40960), &v105, 56);
					v135 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(0u64), iota(0), 56), &v105, 24);
					v138 = add64(v130, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(32256).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(34048).wrapping_add(24u64), iota(0), 56), &v105, 24);
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v146 = cne_r(ld_u8(((fp as u64).wrapping_add(34048).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v147 = v142;
					v148 = and_r(v105, v147);
					v149 = any(&v148);
					if v149 {
						v152 = i6686783e174fb696(cx, fp.wrapping_add(37376), v148, v130);
						v153 = ifbd2336513287a5f(cx, fp.wrapping_add(37376), v148, splat64(v114 as u64), v130, v152);
						v154 = bsl_r(v148, v153, splat(0u32 as u32));
						v156 = ceq_r(v154, splat(4294967295u32 as u32));
						v157 = and_r(v148, v156);
						v158 = v144;
						v159 = bic_r(v157, v158);
						v161 = bsl_r(v157, bsl_r(v159, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v154);
						v164 = v161;
						break 'b12;
					} else {
						v164 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = v146;
					v166 = and_r(v105, v165);
					v167 = any(&v166);
					if v167 {
						v169 = i6686783e174fb696(cx, fp.wrapping_add(37376), v166, v138);
						v170 = ifbd2336513287a5f(cx, fp.wrapping_add(37376), v166, splat64(v114 as u64), v138, v169);
						v171 = bsl_r(v166, v170, splat(0u32 as u32));
						v173 = ceq_r(v171, splat(4294967295u32 as u32));
						v174 = and_r(v166, v173);
						v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
						v178 = v175;
						break 'b15;
					} else {
						v178 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v180 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = i3da52405010071fc(cx, fp.wrapping_add(37376), v105, v56, v180);
				v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v184 = cat_w(v183, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v183); stj_u32(v105, v164, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				{ let i = words1(v183); stj_u32(v105, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d630ce4f71777d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v32.0[r])));
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<1, 2>(v44);
			v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v49.0[r])));
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v35 as u64))) as *const u32, v28.0[r], v49.0[r])));
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1e2454945ea08f3(cx: Cx) {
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
	i096868731f327142(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_added`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1fd57926786050a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b3: {
		v2 = k;
		v54 = fla((fp as u64).wrapping_add(0), 4);
		v55 = (fp as u64).wrapping_add(0);
		v56 = a0.wrapping_sub(v55);
		v57 = add64(v54, splat64(v56 as u64));
		v10 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		v11 = i83e385296a72f8ab(cx, fp.wrapping_add(2560), v2, v10, 65536u64);
		v13 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = if5da3d5a5da37f56(cx, fp.wrapping_add(4096), v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v47 = i83e385296a72f8ab(cx, fp.wrapping_add(2560), v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic280bb98c6a7f0ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v44: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v371: u64;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v201: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v267: R<1>;
	let mut v315: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v317: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v332: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v265: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v353: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v366: R<1>;
	let mut v368: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(276u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(264u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(272u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 1]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v52);
						v81 = lda_u32(add64(a0, splat64(280u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v86);
							v110 = id7bbcc33c600cbc4(cx, fp.wrapping_add(4096), v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = idacb3711ce162660(cx, fp.wrapping_add(5120), v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						(v38, v39, v40, v41) = (v119, v72, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v133 = i5f9aabc326f317f8(cx, fp.wrapping_add(4096), v47, a0, v44, 26u32);
				v134 = bsl_r(v47, v133, splat(4294967295u32 as u32));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v139 = ceq_r(v137, splat(4294967295u32 as u32));
			v140 = and_r(v3, v139);
			v141 = any(&v140);
			if v141 {
				sta_u32(a3, v140, a2);
				(v146, v147) = (v140, 14u32);
				break 'b19;
			} else {
				(v146, v147) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v148 = bic_r(v3, v146);
			v149 = any(&v148);
			if v149 {
				v151 = fla((fp as u64).wrapping_add(1536), 4);
				v371 = (fp as u64).wrapping_add(1536);
				v152 = i27a1917c568993f0(cx, fp.wrapping_add(4096), v148, a0, v137, v371, a3);
				v154 = cne_r(v152, splat(4294967295u32 as u32));
				v155 = and_r(v148, v154);
				v156 = bsl_r(v155, v152, splat(v147 as u32));
				v157 = orr_r(v146, v155);
				v158 = bic_r(v148, v157);
				v159 = any(&v158);
				if v159 {
					v164 = add64(a0, splat64(8u64 as u64));
					v165 = lda_u64(v164, v158);
					v166 = add64(a0, splat64(40u64 as u64));
					v167 = lda_u64(v164, v158);
					v168 = i8855ca9a274a3015(cx, fp.wrapping_add(5120), v158, v165, v166, v167, a2);
					(v171, v172, v173, v174, v175, v176, v177) = (v158, v168, v157, v156, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v178 = any(&v171);
							if v178 {
								v189 = cne_r(v172, splat(4294967295u32 as u32));
								v190 = and_r(v171, v189);
								v191 = any(&v190);
								if v191 {
									'b35: {
										v194 = ibafeddca36fce36b(cx, fp.wrapping_add(4096), v190, a0, v172);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 1]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = idacb3711ce162660(cx, fp.wrapping_add(5120), v197, a0, v172);
											v206 = bsl_r(v197, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v195);
											v209 = v206;
											break 'b35;
										} else {
											v209 = v195;
											break 'b35;
										}
									}
									'b43: {
										v210 = v209;
										v211 = and_r(v190, v210);
										v212 = bic_r(v190, v211);
										v213 = bic_r(v212, v173);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v216 = idacb3711ce162660(cx, fp.wrapping_add(5120), v213, a0, v172);
												v219 = cne_r(and_r(v216, splat(65535u32 as u32)), splat(41u32 as u32));
												v220 = and_r(v213, v219);
												v221 = any(&v220);
												if v221 {
													sta_u32(a3, v220, a2);
													v233 = bsl_r(v220, splat(15u32 as u32), v174);
													v234 = orr_r(v173, v220);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v173, v174);
													break 'b46;
												}
											}
											v239 = bic_r(v213, v211);
											v240 = bic_r(v239, v237);
											v241 = any(&v240);
											if v241 {
												'b59: {
													v244 = ceq_r(v175, splat(0u32 as u32));
													v245 = and_r(v240, v244);
													v246 = any(&v245);
													if v246 {
														v249 = icc1cf10fa6329365(cx, fp.wrapping_add(4096), v245, a0, v172);
														v250 = bsl_w(v245, v249, v176);
														v253 = v250;
														break 'b59;
													} else {
														v253 = v176;
														break 'b59;
													}
												}
												'b65: {
													v255 = ceq_r(v175, splat(1u32 as u32));
													v256 = and_r(v240, v255);
													v257 = any(&v256);
													if v257 {
														v259 = icc1cf10fa6329365(cx, fp.wrapping_add(4096), v256, a0, v172);
														v260 = bsl_w(v256, v259, v177);
														v263 = v260;
														break 'b65;
													} else {
														v263 = v177;
														break 'b65;
													}
												}
												v265 = bsl_r(v240, add_r(v175, splat(1u32 as u32)), v175);
												(v224, v225, v226, v227, v228) = (v237, v238, v265, v253, v263);
												break 'b43;
											} else {
												(v224, v225, v226, v227, v228) = (v237, v238, v175, v176, v177);
												break 'b43;
											}
										} else {
											(v224, v225, v226, v227, v228) = (v173, v174, v175, v176, v177);
											break 'b43;
										}
									}
									v229 = bic_r(v190, v224);
									v230 = any(&v229);
									if v230 {
										v267 = i34c7bb1d44245c6f(cx, fp.wrapping_add(4096), v229, a0, a2, v172);
										(v171, v172, v173, v174, v175, v176, v177) = (v229, v267, v224, v225, v226, v227, v228);
										continue 'l25;
									} else {
										(v180, v181, v182, v183, v184) = (v224, v228, v226, v225, v227);
										break 'b30;
									}
								} else {
									(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
									break 'b30;
								}
							} else {
								(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
								break 'b30;
							}
						}
						v185 = bic_r(v158, v180);
						v186 = any(&v185);
						if v186 {
							'b40: {
								v270 = add64(a0, splat64(232u64 as u64));
								v271 = lda_u64(v270, v185);
								v272 = eq64(v181, v271);
								v273 = v272;
								v274 = and_r(v185, v273);
								v275 = lda_u64(v270, v274);
								v277 = and_r(v272, ne64(v275, splat64((0i64 as i64) as u64)));
								v279 = and_r(v277, ceq_r(v182, splat(3u32 as u32)));
								v280 = add64(a0, splat64(240u64 as u64));
								v281 = lda_u64(v280, v185);
								v282 = eq64(v181, v281);
								v283 = v282;
								v284 = and_r(v185, v283);
								v285 = lda_u64(v280, v284);
								v287 = and_r(v282, ne64(v285, splat64((0i64 as i64) as u64)));
								v288 = clt_r(v182, splat(3u32 as u32));
								v292 = orr_r(v288, ceq_r(orr_r(v279, v287), R([vdupq_n_u32(0); 1])));
								v293 = and_r(v185, v292);
								v294 = any(&v293);
								if v294 {
									sta_u32(a3, v293, a2);
									v298 = bsl_r(v293, splat(15u32 as u32), v183);
									v299 = orr_r(v180, v293);
									(v302, v303) = (v299, v298);
									break 'b40;
								} else {
									(v302, v303) = (v180, v183);
									break 'b40;
								}
							}
							v304 = bic_r(v185, v302);
							v305 = any(&v304);
							if v305 {
								v307 = lda_u64(v164, v304);
								v308 = lda_u64(v164, v304);
								v309 = i8855ca9a274a3015(cx, fp.wrapping_add(5120), v304, v307, v166, v308, a2);
								(v312, v313, v314) = (v304, v309, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v315 = any(&v312);
										if v315 {
											v320 = cne_r(v313, splat(4294967295u32 as u32));
											v321 = and_r(v312, v320);
											v322 = any(&v321);
											if v322 {
												'b64: {
													v325 = ibafeddca36fce36b(cx, fp.wrapping_add(4096), v321, a0, v313);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = idacb3711ce162660(cx, fp.wrapping_add(5120), v328, a0, v313);
														v337 = bsl_r(v328, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v326);
														v340 = v337;
														break 'b64;
													} else {
														v340 = v326;
														break 'b64;
													}
												}
												'b70: {
													v341 = v340;
													v342 = and_r(v321, v341);
													v343 = bic_r(v321, v342);
													v344 = bic_r(v343, v302);
													v345 = any(&v344);
													if v345 {
														'b71: {
															v348 = cge_r(v314, splat(2u32 as u32));
															v349 = and_r(v344, v348);
															v350 = any(&v349);
															if v350 {
																v358 = lda_u64(add64(a0, splat64(176u64 as u64)), v349);
																v359 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
																v360 = icc1cf10fa6329365(cx, fp.wrapping_add(4096), v349, a0, v313);
																i7746aa8fa5900e3a(cx, fp.wrapping_add(4096), v349, a1, 8u32, v358, v359, v184, v181, v360, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v366 = bsl_r(v344, add_r(v314, splat(1u32 as u32)), v314);
														v353 = v366;
														break 'b70;
													} else {
														v353 = v314;
														break 'b70;
													}
												}
												v354 = bic_r(v321, v302);
												v355 = any(&v354);
												if v355 {
													v368 = i34c7bb1d44245c6f(cx, fp.wrapping_add(4096), v354, a0, a2, v313);
													(v312, v313, v314) = (v354, v368, v353);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v317 = bsl_r(v304, splat(4294967295u32 as u32), v303);
									v162 = v317;
									break 'b24;
								}
							} else {
								v162 = v303;
								break 'b24;
							}
						} else {
							v162 = v183;
							break 'b24;
						}
					}
				} else {
					v162 = v156;
					break 'b24;
				}
			} else {
				v162 = splat(v147 as u32);
				break 'b24;
			}
		}
		return v162;
	}
}

