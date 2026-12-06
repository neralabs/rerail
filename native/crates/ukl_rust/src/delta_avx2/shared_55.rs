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
pub(super) unsafe fn ib5df8c0bc4221ad3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: i64;
	let mut v34: i64;
	let mut v35: R<2>;
	let mut v251: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v246: u64;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<2>;
	let mut v247: u64;
	let mut v111: R<2>;
	let mut v248: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v249: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v184: R<1>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v253: u64;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v227: R<1>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v34 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v35 = fla((fp as u64).wrapping_add(9472), 4);
		v251 = (fp as u64).wrapping_add(9472);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v37 = fla((fp as u64).wrapping_add(9728), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v39 = fla((fp as u64).wrapping_add(9984), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v41 = fla((fp as u64).wrapping_add(10240), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v43 = fla((fp as u64).wrapping_add(10496), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v45 = fla((fp as u64).wrapping_add(10752), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v47 = fla((fp as u64).wrapping_add(10880), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v49 = ib3f477f2df2571af(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v50 = fla((fp as u64).wrapping_add(11264), 4);
		v246 = (fp as u64).wrapping_add(11264);
		v51 = iff23712d875b90dd(cx, fp.wrapping_add(15872), v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v246);
		v52 = v27.wrapping_add(1448u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v54), 1);
		v58 = ceq_r(v57, v51);
		v59 = v27.wrapping_add(936u32);
		v61 = add_r(splat(v59 as u32), mul_r(splat(8u32 as u32), a2));
		v64 = ldg_u64_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v61), 1);
		v65 = i3875c68ef30f423d(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v66 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
		v67 = v66;
		v68 = and_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i317085e6671defcc(cx, fp.wrapping_add(25600), v68, a0, v32, v34, a2);
			v72 = ic71a5fbcc59c987a(cx, fp.wrapping_add(35328), v68, a0, v30, v71);
			v73 = fla((fp as u64).wrapping_add(32000), 80);
			id0c556777846919c(cx, fp.wrapping_add(35328), v68, a0, v72);
			v75 = fla((fp as u64).wrapping_add(44032), 80);
			cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v68, 80);
			v77 = i807e0ae184dc55f4(cx, fp.wrapping_add(35328), v68, v73, v71, splat(4u32 as u32));
			v78 = i52b4a07ff3b4ea73(cx, fp.wrapping_add(15872), v68, v28, v77);
			v79 = bsl_r(v68, v78, v66);
			v82 = v79;
			break 'b3;
		} else {
			v82 = v66;
			break 'b3;
		}
	}
	'b6: {
		v83 = v82;
		v84 = and_r(v2, v83);
		v85 = any(&v84);
		if v85 {
			{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v84, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v88 = v58;
			v89 = and_r(v84, v88);
			v90 = bic_r(v84, v88);
			v92 = lt64(v64, splat64(65536u64 as u64));
			v93 = bic_r(v89, v92);
			{ let v: R<2> = bsl_w(v90, splat64(65536u64 as u64), bsl_w(v93, splat64(65536u64 as u64), v64)); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v84, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v84, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v90, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v84, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v100 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			{ let v: R<2> = v100; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v84, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v84, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v102 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v84, 48);
			v106 = v84;
			break 'b6;
		} else {
			v106 = v14;
			break 'b6;
		}
	}
	v107 = bic_r(v2, v106);
	v108 = any(&v107);
	if v108 {
		'b11: {
			v110 = fla((fp as u64).wrapping_add(12544), 4);
			v247 = (fp as u64).wrapping_add(12544);
			v111 = fla((fp as u64).wrapping_add(12800), 4);
			v248 = (fp as u64).wrapping_add(12800);
			v112 = i5b4f51fedabac604(cx, fp.wrapping_add(15872), v107, splat64(a0 as u64), splat64(a1 as u64), a2, v247, v248);
			v113 = ceq_r(v112, splat(4294967295u32 as u32));
			v114 = v113;
			v115 = and_r(v107, v114);
			v116 = any(&v115);
			if v116 {
				v119 = i317085e6671defcc(cx, fp.wrapping_add(25600), v115, a0, v32, v34, a2);
				v120 = ic71a5fbcc59c987a(cx, fp.wrapping_add(35328), v115, a0, v30, v119);
				v121 = fla((fp as u64).wrapping_add(32000), 80);
				id0c556777846919c(cx, fp.wrapping_add(35328), v115, a0, v120);
				v123 = fla((fp as u64).wrapping_add(44032), 80);
				cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v115, 80);
				v125 = i807e0ae184dc55f4(cx, fp.wrapping_add(35328), v115, v121, v119, splat(5u32 as u32));
				v126 = ib3f477f2df2571af(cx, fp.wrapping_add(15872), v115, a0, a1, a2);
				v127 = i067df48eef16ca5c(cx, fp.wrapping_add(15872), v115, v28, v125, v126);
				v129 = bsl_r(v115, cne_r(v127, splat(4294967295u32 as u32)), v113);
				v132 = v129;
				break 'b11;
			} else {
				v132 = v113;
				break 'b11;
			}
		}
		v133 = v132;
		v134 = and_r(v107, v133);
		v135 = fla((fp as u64).wrapping_add(14336), 4);
		cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v134, 48);
		v137 = orr_r(v106, v134);
		v138 = bic_r(v107, v137);
		v139 = any(&v138);
		if v139 {
			'b18: {
				v141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
				v143 = cne_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v138, v143);
				v145 = bic_r(v138, v143);
				v146 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r))));
				v147 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r))));
				v148 = bsl_r(v145, v147, v146);
				v149 = fla((fp as u64).wrapping_add(11520), 4);
				v249 = (fp as u64).wrapping_add(11520);
				v150 = i8841965ccc990e68(cx, fp.wrapping_add(15872), v138, v49, v51, v249);
				{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v138, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v152 = i6a930554ba8a5950(cx, fp.wrapping_add(15872), v138, a0, v148, 0u64, 0u32);
				{ let v: R<2> = v152; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v138, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v138, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r))));
				v155 = add64(v35, splat64(1024u64 as u64));
				v156 = i3425470ae91f811e(cx, fp.wrapping_add(15872), v138, splat64(a0 as u64), v148, v150, v154, v251.wrapping_add(1024u64));
				{ let v: R<2> = v156; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v138, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v138, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v158 = i3875c68ef30f423d(cx, fp.wrapping_add(15872), v138, a0, a1, a2);
				v160 = ceq_r(v158, R([vdupq_n_u32(0); 1]));
				v161 = and_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					'b19: {
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v161, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v161, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v161, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v167 = v58;
						v168 = and_r(v161, v167);
						v169 = any(&v168);
						if v169 {
							v177 = lt64(v64, splat64(65536u64 as u64));
							v178 = bic_r(v168, v177);
							{ let v: R<2> = bsl_w(v178, splat64(65536u64 as u64), v64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v168, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v168, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v168, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
					{ let v = orr_r(v184, splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v161, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v187 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					{ let v: R<2> = v187; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v161, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v161, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v161, 48);
					v190 = orr_r(v137, v161);
					v172 = v190;
					break 'b18;
				} else {
					v172 = v137;
					break 'b18;
				}
			}
			v173 = bic_r(v138, v172);
			v174 = any(&v173);
			if v174 {
				'b26: {
					v192 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v193 = fla((fp as u64).wrapping_add(13568), 4);
					v253 = (fp as u64).wrapping_add(13568);
					v194 = i23a7bbb1ea70b2a3(cx, fp.wrapping_add(15872), v173, splat64(a0 as u64), splat64(a1 as u64), a2, v148, v51, v192, v253);
					v195 = v58;
					v196 = bic_r(v173, v195);
					{ let v: R<2> = bsl_w(v196, v194, v64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v173, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v173, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r))));
					{ let v = bsl_r(v196, v199, splat(7u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v173, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r))));
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = and_r(v173, v204);
					v206 = any(&v205);
					if v206 {
						'b27: {
							v209 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v211 = lt64(splat64(65536u64 as u64), v209);
							v212 = and_r(v205, v211);
							v213 = any(&v212);
							if v213 {
								{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v212, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v212, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v227 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
						{ let v = orr_r(v227, splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v205, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v216 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					{ let v: R<2> = v216; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v173, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v173, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r))));
					v220 = cne_r(v218, splat(0u32 as u32));
					v221 = bic_r(v173, v220);
					v222 = any(&v221);
					if v222 {
						v231 = i36e140370897089d(cx, fp.wrapping_add(15872), v221, a0, a1, a2, a3, v194);
						v232 = bsl_w(v221, v231, splat64(18446744073709551615u64 as u64));
						v235 = v232;
						break 'b30;
					} else {
						v235 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v237 = ne64(v235, splat64(18446744073709551615u64 as u64));
					v238 = and_r(v173, v237);
					v239 = any(&v238);
					if v239 {
						{ let v: R<2> = v235; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v238, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v238, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v173, 48);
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

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5e0efe125dae1a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v307: u64;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v315: u64;
	let mut v317: u64;
	let mut v318: u64;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v340: u64;
	let mut v342: u64;
	let mut v343: u64;
	let mut v344: u32;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v358: bool;
	let mut v414: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v426: bool;
	let mut v422: u64;
	let mut v423: u32;
	let mut v424: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v373: u64;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v378: R<1>;
	let mut v429: R<1>;
	let mut v193: bool;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v390: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v461: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v411: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v232: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v509: bool;
	let mut v560: u64;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v244: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v571: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v289: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v572: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v588: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v606: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v557: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v682: bool;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v689: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v707: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v722: bool;
	let mut v713: R<1>;
	let mut v714: bool;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v845: R<1>;
	let mut v846: u32;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v737: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v850: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v751: bool;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v665: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v868: R<1>;
	let mut v769: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v885: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v787: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v792: R<2>;
	let mut v794: R<2>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v800: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v898: R<1>;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v903: R<2>;
	let mut v905: R<2>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v919: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v819: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v924: R<1>;
	let mut v926: R<1>;
	let mut v929: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v840: u32;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v950: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i66bf22d8191d49a1(cx, fp.wrapping_add(37376), v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i7e9e92dc239079c4(cx, fp.wrapping_add(37376), v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i8c86c8ca13555678(cx, fp.wrapping_add(37376), v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i6894f8d8fd1e63d6(cx, fp.wrapping_add(37376), v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((fp as u64).wrapping_add(43264), 80);
										id0c556777846919c(cx, fp.wrapping_add(46592), v141, a0, v123);
										v158 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b42: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = i8c86c8ca13555678(cx, fp.wrapping_add(37376), v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b42;
								} else {
									v178 = v151;
									break 'b42;
								}
							}
							v179 = fla((fp as u64).wrapping_add(12544), 368);
							v180 = fla((fp as u64).wrapping_add(24320), 368);
							i98447e4301aba7b3(cx, fp.wrapping_add(37376), v130, a0, a1, v44, v78);
							v182 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v130, 368);
							i947a7349a76e4057(cx, fp.wrapping_add(37376), v130, splat64(a0 as u64), v179, v44, v147);
							v186 = i69a4c17ba567d3ca(cx, fp.wrapping_add(37376), v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b82: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															'b89: {
																v224 = id802ef39316727ca(cx, fp.wrapping_add(47104), v213, a0, v123, v189);
																v225 = cne_r(v224, splat(4294967295u32 as u32));
																v226 = v225;
																v227 = and_r(v213, v226);
																v228 = any(&v227);
																if v228 {
																	v234 = fla((fp as u64).wrapping_add(43776), 80);
																	id0c556777846919c(cx, fp.wrapping_add(47104), v227, a0, v224);
																	v236 = fla((fp as u64).wrapping_add(55808), 80);
																	cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v227, 80);
																	v238 = i81d5af49652fed98(cx, fp.wrapping_add(47104), v227, splat64(a0 as u64), v123, v224, v234, v189);
																	v239 = bsl_r(v227, v238, v225);
																	v242 = v239;
																	break 'b89;
																} else {
																	v242 = v225;
																	break 'b89;
																}
															}
															v244 = bsl_r(v213, ceq_r(v242, R([vdupq_n_u32(0); 1])), v211);
															v231 = v244;
															break 'b82;
														} else {
															v231 = v211;
															break 'b82;
														}
													}
													v232 = bsl_r(v207, v231, v116);
													v217 = v232;
													break 'b74;
												} else {
													v217 = v116;
													break 'b74;
												}
											}
											'b92: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v246 = ifebcdd114b303460(cx, fp.wrapping_add(37376), v221, a0, a1, v44, v78, v189);
													v248 = ceq_r(v246, R([vdupq_n_u32(0); 1]));
													v249 = and_r(v221, v248);
													v250 = orr_r(v219, v249);
													v251 = bic_r(v221, v250);
													v252 = bic_r(v251, v190);
													v253 = any(&v252);
													if v253 {
														'b107: {
															v262 = cne_r(v147, splat(4294967295u32 as u32));
															v263 = v262;
															v264 = and_r(v252, v263);
															v265 = any(&v264);
															if v265 {
																v268 = ibced0880870e2b05(cx, fp.wrapping_add(37376), v264, a0, v33, v79, v44, v147, v78, v189, v178);
																v270 = bsl_r(v264, ceq_r(v268, R([vdupq_n_u32(0); 1])), v262);
																v273 = v270;
																break 'b107;
															} else {
																v273 = v262;
																break 'b107;
															}
														}
														v274 = v273;
														v275 = and_r(v252, v274);
														v276 = orr_r(v250, v275);
														v277 = bic_r(v252, v276);
														v278 = bic_r(v277, v190);
														v279 = any(&v278);
														if v279 {
															v281 = i4e54a37914b048f4(cx, fp.wrapping_add(37376), v278, splat64(a0 as u64), a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v282 = bsl_r(v278, v281, v191);
															if a2 {
																v285 = bsl_r(v278, v281, v192);
																v286 = orr_r(v190, v278);
																(v256, v257, v258) = (v286, v282, v285);
																break 'b92;
															} else {
																(v256, v257, v258) = (v190, v282, v192);
																break 'b92;
															}
														} else {
															(v256, v257, v258) = (v190, v191, v192);
															break 'b92;
														}
													} else {
														(v256, v257, v258) = (v190, v191, v192);
														break 'b92;
													}
												} else {
													(v256, v257, v258) = (v190, v191, v192);
													break 'b92;
												}
											}
											v259 = bic_r(v203, v256);
											v260 = any(&v259);
											if v260 {
												v289 = i69a4c17ba567d3ca(cx, fp.wrapping_add(37376), v259, v179);
												(v188, v189, v190, v191, v192) = (v259, v289, v256, v257, v258);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v256, v257, v258);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b85: {
										v293 = cne_r(v147, splat(4294967295u32 as u32));
										v294 = and_r(v198, v293);
										v295 = bic_r(v198, v293);
										v296 = any(&v294);
										if v296 {
											v299 = icee55dbd6919c631(cx, fp.wrapping_add(37376), v294, a0, a1, v147, a2, a3, a4, v196);
											v302 = v299;
											break 'b85;
										} else {
											v302 = splat(v14 as u32);
											break 'b85;
										}
									}
									v304 = bsl_r(v198, bsl_r(v295, v196, v302), v197);
									v305 = orr_r(v195, v198);
									(v87, v88, v89) = (v305, v304, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v307 = a0.wrapping_add(208u64);
					v308 = i351e915c2c230334(cx, fp.wrapping_add(37376), v90, v33, v307, v44);
					v310 = cne_r(v308, splat(4294967295u32 as u32));
					v311 = and_r(v90, v310);
					v312 = any(&v311);
					if v312 {
						v315 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v307 as u64) as *const u8, (v315 as u64) as *mut u8, 56);
						v317 = (fp as u64).wrapping_add(37384);
						v318 = (((v317 as u64)) as *const u64).read_unaligned();
						v320 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v308));
						v323 = ldg_u32_o((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v311, v320), 1);
						v324 = if04048f01abe6001(cx, fp.wrapping_add(37376), v311, v307, v308);
						v326 = cge_r(v323, v324);
						v327 = and_r(v311, v326);
						v328 = bsl_r(v327, splat(0u32 as u32), v88);
						v329 = orr_r(v87, v327);
						v330 = bic_r(v311, v329);
						v331 = any(&v330);
						if v331 {
							v340 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v307 as u64) as *const u8, (v340 as u64) as *mut u8, 56);
							v342 = (((v340 as u64)) as *const u64).read_unaligned();
							v343 = (fp as u64).wrapping_add(43040);
							v344 = (((v343 as u64)) as *const u32).read_unaligned();
							v345 = add_r(splat(v344 as u32), v308);
							v349 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v342 as u64))) as *const u32, v345.0[r], v330.0[r])));
							v350 = i1901fc0ceec05509(cx, fp.wrapping_add(45568), v330, a0, v349);
							(v353, v354, v355, v356, v357) = (v330, v323, v329, v89, v328);
							'l26: loop {
								'b40: {
									v358 = any(&v353);
									if v358 {
										v368 = clt_r(v354, v324);
										v369 = and_r(v353, v368);
										v370 = any(&v369);
										if v370 {
											'b48: {
												v373 = id8df326d953993b2(cx, fp.wrapping_add(37376), v369, a0);
												if ((v373 != 0u64)) {
													{ let b = bits(&v369); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v373.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v381 = iaaa2512cb2e42290(cx, fp.wrapping_add(37376), v369, splat64(a0 as u64), a1, v350, v354);
												v383 = ceq_r(v381, R([vdupq_n_u32(0); 1]));
												v384 = and_r(v369, v383);
												v385 = bic_r(v369, v384);
												v386 = bic_r(v385, v355);
												v387 = any(&v386);
												if v387 {
													v390 = lda_u64(add64(v350, splat64(600u64 as u64)), v386);
													v396 = lda_u32(add64(v350, add64(v390, cat_w(mul_r(splat(4u32 as u32), v354), R([vdupq_n_u32(0); 1])))), v386);
													v397 = i4e54a37914b048f4(cx, fp.wrapping_add(37376), v386, splat64(a0 as u64), a1, v354, v396, a3, a4, v356);
													v398 = bsl_r(v386, v397, v356);
													if a2 {
														v407 = bsl_r(v386, v397, v357);
														v408 = orr_r(v355, v386);
														(v401, v402, v403) = (v408, v398, v407);
														break 'b62;
													} else {
														(v401, v402, v403) = (v355, v398, v357);
														break 'b62;
													}
												} else {
													(v401, v402, v403) = (v355, v356, v357);
													break 'b62;
												}
											}
											v404 = bic_r(v369, v401);
											v405 = any(&v404);
											if v405 {
												v411 = add_r(v354, splat(1u32 as u32));
												(v353, v354, v355, v356, v357) = (v404, v411, v401, v402, v403);
												continue 'l26;
											} else {
												(v360, v361, v362) = (v401, v402, v403);
												break 'b40;
											}
										} else {
											(v360, v361, v362) = (v355, v356, v357);
											break 'b40;
										}
									} else {
										(v360, v361, v362) = (v355, v356, v357);
										break 'b40;
									}
								}
								v363 = bic_r(v330, v360);
								v364 = bsl_r(v363, v361, v362);
								v365 = orr_r(v360, v363);
								(v334, v335, v336) = (v365, v364, v361);
								break 'b23;
							}
						} else {
							(v334, v335, v336) = (v329, v328, v89);
							break 'b23;
						}
					} else {
						(v334, v335, v336) = (v87, v88, v89);
						break 'b23;
					}
				}
				v337 = bic_r(v90, v334);
				v338 = any(&v337);
				if v338 {
					'b41: {
						v414 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v307 as u64) as *const u8, (v414 as u64) as *mut u8, 56);
						v416 = (fp as u64).wrapping_add(37416);
						v417 = (((v416 as u64)) as *const u32).read_unaligned();
						v418 = (v417 <= 1u32);
						if v418 {
							v426 = v418;
							break 'b41;
						} else {
							v422 = (fp as u64).wrapping_add(37420);
							v423 = (((v422 as u64)) as *const u32).read_unaligned();
							v424 = (v423 == 2u32);
							v426 = v424;
							break 'b41;
						}
					}
					if ((!v426)) {
						v429 = bsl_r(v337, splat(0u32 as u32), v335);
						v63 = v429;
						break 'b5;
					} else {
						if v338 {
							'b63: {
								v432 = mul_r(splat(8u32 as u32), v44);
								v435 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v432, splat(2u32 as u32))));
								v438 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v337, v435), 1);
								v441 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v432, splat(3u32 as u32))));
								v444 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v337, v441), 1);
								v445 = ceq_r(v438, splat(4294967295u32 as u32));
								v446 = v445;
								v447 = bic_r(v337, v446);
								v448 = any(&v447);
								if v448 {
									v451 = fla((fp as u64).wrapping_add(43264), 80);
									id0c556777846919c(cx, fp.wrapping_add(46592), v447, a0, v438);
									v453 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v447, 80);
									v456 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v457 = bsl_r(v447, v456, splat(0u32 as u32));
									v460 = v457;
									break 'b63;
								} else {
									v460 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v461 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v337, v51), 1);
								v465 = cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v461.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v466 = bic_r(v337, v465);
								v468 = bsl_r(v466, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v469 = i75e9e6aa986caa00(cx, fp.wrapping_add(37376), v337, a0);
								v470 = v468;
								v471 = i1ce11651dbf4bb8e(cx, fp.wrapping_add(37376), v337, v307, v470, v469);
								v472 = sub_r(R([vdupq_n_u32(0); 1]), v470);
								v473 = i1ce11651dbf4bb8e(cx, fp.wrapping_add(37376), v337, v307, v472, v469);
								v475 = ceq_r(v444, splat(4294967295u32 as u32));
								v476 = and_r(v337, v475);
								v477 = any(&v476);
								if v477 {
									v481 = orr_r(v445, ceq_r(v473, R([vdupq_n_u32(0); 1])));
									v482 = and_r(v476, v481);
									v483 = bsl_r(v482, splat(0u32 as u32), v335);
									v484 = orr_r(v334, v482);
									v485 = bic_r(v476, v484);
									v486 = any(&v485);
									if v486 {
										v495 = fla((fp as u64).wrapping_add(12800), 368);
										v496 = fla((fp as u64).wrapping_add(24576), 368);
										i2038aa69780055a3(cx, fp.wrapping_add(37376), v485, a0, v438);
										v498 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v485, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v485, 368);
										v501 = i69a4c17ba567d3ca(cx, fp.wrapping_add(37376), v485, v495);
										(v504, v505, v506, v507, v508) = (v485, v501, v484, v336, v483);
										'l86: loop {
											'b103: {
												v509 = any(&v504);
												if v509 {
													v519 = cne_r(v505, splat(4294967295u32 as u32));
													v520 = and_r(v504, v519);
													v521 = any(&v520);
													if v521 {
														'b113: {
															v524 = ifebcdd114b303460(cx, fp.wrapping_add(37376), v520, a0, a1, v44, v438, v505);
															v525 = ceq_r(v524, R([vdupq_n_u32(0); 1]));
															v526 = v525;
															v527 = bic_r(v520, v526);
															v528 = any(&v527);
															if v528 {
																v531 = i80bf709f2affaae3(cx, fp.wrapping_add(37376), v527, a0, a1, v44, v505, (-1i64 as i32));
																v533 = bsl_r(v527, ceq_r(v531, R([vdupq_n_u32(0); 1])), v525);
																v536 = v533;
																break 'b113;
															} else {
																v536 = v525;
																break 'b113;
															}
														}
														'b125: {
															v537 = v536;
															v538 = and_r(v520, v537);
															v539 = bic_r(v520, v538);
															v540 = bic_r(v539, v506);
															v541 = any(&v540);
															if v541 {
																v543 = i4e54a37914b048f4(cx, fp.wrapping_add(37376), v540, splat64(a0 as u64), a1, v505, v472, a3, a4, v507);
																v544 = bsl_r(v540, v543, v507);
																if a2 {
																	v553 = bsl_r(v540, v543, v508);
																	v554 = orr_r(v506, v540);
																	(v547, v548, v549) = (v554, v544, v553);
																	break 'b125;
																} else {
																	(v547, v548, v549) = (v506, v544, v508);
																	break 'b125;
																}
															} else {
																(v547, v548, v549) = (v506, v507, v508);
																break 'b125;
															}
														}
														v550 = bic_r(v520, v547);
														v551 = any(&v550);
														if v551 {
															v557 = i69a4c17ba567d3ca(cx, fp.wrapping_add(37376), v550, v495);
															(v504, v505, v506, v507, v508) = (v550, v557, v547, v548, v549);
															continue 'l86;
														} else {
															(v511, v512, v513) = (v547, v548, v549);
															break 'b103;
														}
													} else {
														(v511, v512, v513) = (v506, v507, v508);
														break 'b103;
													}
												} else {
													(v511, v512, v513) = (v506, v507, v508);
													break 'b103;
												}
											}
											v514 = bic_r(v485, v511);
											v515 = bsl_r(v514, v512, v513);
											v516 = orr_r(v511, v514);
											(v489, v490, v491) = (v516, v512, v515);
											break 'b79;
										}
									} else {
										(v489, v490, v491) = (v484, v336, v483);
										break 'b79;
									}
								} else {
									(v489, v490, v491) = (v334, v336, v335);
									break 'b79;
								}
							}
							v492 = bic_r(v337, v489);
							v493 = any(&v492);
							if v493 {
								'b106: {
									v560 = id8df326d953993b2(cx, fp.wrapping_add(37376), v492, a0);
									v561 = v471;
									v562 = and_r(v492, v561);
									v563 = bic_r(v492, v561);
									v564 = any(&v562);
									if v564 {
										v567 = bic_r(v562, v475);
										v568 = any(&v567);
										if v568 {
											v574 = fla((fp as u64).wrapping_add(43264), 80);
											id0c556777846919c(cx, fp.wrapping_add(46592), v567, a0, v444);
											v576 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v567, 80);
											v579 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v580 = bsl_r(v567, v579, splat(0u32 as u32));
											v571 = v580;
											break 'b106;
										} else {
											v571 = splat(0u32 as u32);
											break 'b106;
										}
									} else {
										v571 = splat(v14 as u32);
										break 'b106;
									}
								}
								v572 = bsl_r(v563, v460, v571);
								(v583, v584, v585, v586, v587) = (v492, v460, v489, v490, v491);
								'l110: loop {
									'b122: {
										v588 = any(&v583);
										if v588 {
											v597 = clt_r(v584, v572);
											v598 = and_r(v583, v597);
											v599 = any(&v598);
											if v599 {
												'b132: {
													if ((v560 != 0u64)) {
														{ let b = bits(&v598); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b132;
													} else {
														break 'b132;
													}
												}
												'b138: {
													v609 = id802ef39316727ca(cx, fp.wrapping_add(47104), v598, a0, v444, v584);
													v610 = cne_r(v609, splat(4294967295u32 as u32));
													v611 = v610;
													v612 = and_r(v598, v611);
													v613 = any(&v612);
													if v613 {
														v615 = fla((fp as u64).wrapping_add(43776), 80);
														id0c556777846919c(cx, fp.wrapping_add(47104), v612, a0, v609);
														v617 = fla((fp as u64).wrapping_add(55808), 80);
														cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v612, 80);
														v619 = i81d5af49652fed98(cx, fp.wrapping_add(47104), v612, splat64(a0 as u64), v444, v609, v615, v584);
														v620 = bsl_r(v612, v619, v610);
														v623 = v620;
														break 'b138;
													} else {
														v623 = v610;
														break 'b138;
													}
												}
												'b146: {
													v624 = ceq_r(v623, R([vdupq_n_u32(0); 1]));
													v625 = v624;
													v626 = bic_r(v598, v625);
													v627 = any(&v626);
													if v627 {
														v629 = ifebcdd114b303460(cx, fp.wrapping_add(37376), v626, a0, a1, v44, v444, v584);
														v631 = bsl_r(v626, ceq_r(v629, R([vdupq_n_u32(0); 1])), v624);
														v634 = v631;
														break 'b146;
													} else {
														v634 = v624;
														break 'b146;
													}
												}
												'b153: {
													v635 = v634;
													v636 = bic_r(v598, v635);
													v637 = any(&v636);
													if v637 {
														v639 = i80bf709f2affaae3(cx, fp.wrapping_add(37376), v636, a0, a1, v44, v584, (1i64 as i32));
														v641 = bsl_r(v636, ceq_r(v639, R([vdupq_n_u32(0); 1])), v634);
														v644 = v641;
														break 'b153;
													} else {
														v644 = v634;
														break 'b153;
													}
												}
												'b166: {
													v645 = v644;
													v646 = and_r(v598, v645);
													v647 = bic_r(v598, v646);
													v648 = bic_r(v647, v585);
													v649 = any(&v648);
													if v649 {
														v651 = i4e54a37914b048f4(cx, fp.wrapping_add(37376), v648, splat64(a0 as u64), a1, v584, v470, a3, a4, v586);
														v652 = bsl_r(v648, v651, v586);
														if a2 {
															v661 = bsl_r(v648, v651, v587);
															v662 = orr_r(v585, v648);
															(v655, v656, v657) = (v662, v652, v661);
															break 'b166;
														} else {
															(v655, v656, v657) = (v585, v652, v587);
															break 'b166;
														}
													} else {
														(v655, v656, v657) = (v585, v586, v587);
														break 'b166;
													}
												}
												v658 = bic_r(v598, v655);
												v659 = any(&v658);
												if v659 {
													v665 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v658, v665, v655, v656, v657);
													continue 'l110;
												} else {
													(v590, v591, v592) = (v655, v656, v657);
													break 'b122;
												}
											} else {
												(v590, v591, v592) = (v585, v586, v587);
												break 'b122;
											}
										} else {
											(v590, v591, v592) = (v585, v586, v587);
											break 'b122;
										}
									}
									v593 = bic_r(v492, v590);
									v594 = any(&v593);
									if v594 {
										v670 = orr_r(v445, ceq_r(v473, R([vdupq_n_u32(0); 1])));
										v671 = and_r(v593, v670);
										v672 = bsl_r(v671, v591, v592);
										v673 = orr_r(v590, v671);
										v674 = bic_r(v593, v673);
										v675 = any(&v674);
										if v675 {
											(v680, v681) = (v674, v444);
											'l137: loop {
												'b145: {
													v682 = any(&v680);
													if v682 {
														v689 = cne_r(v681, splat(4294967295u32 as u32));
														v692 = and_r(v689, cne_r(v681, v438));
														v693 = and_r(v680, v692);
														v694 = any(&v693);
														if v694 {
															v697 = fla((fp as u64).wrapping_add(13312), 80);
															id0c556777846919c(cx, fp.wrapping_add(37376), v693, a0, v681);
															v699 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v693, 80);
															v702 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v703 = bsl_r(v693, v702, v681);
															v704 = bic_r(v693, v673);
															(v680, v681) = (v704, v703);
															continue 'l137;
														} else {
															break 'b145;
														}
													} else {
														break 'b145;
													}
												}
												'b152: {
													v685 = ceq_r(v681, v438);
													v686 = and_r(v674, v685);
													v687 = any(&v686);
													if v687 {
														v707 = bsl_r(v686, v444, v681);
														(v716, v717, v718, v719, v720, v721) = (v686, v707, splat(v14 as u32), v673, v591, v672);
														'l151: loop {
															'b162: {
																v722 = any(&v716);
																if v722 {
																	v729 = cne_r(v717, v438);
																	v730 = and_r(v716, v729);
																	v731 = any(&v730);
																	if v731 {
																		v734 = fla((fp as u64).wrapping_add(13312), 80);
																		v735 = fla((fp as u64).wrapping_add(15872), 80);
																		id0c556777846919c(cx, fp.wrapping_add(37376), v730, a0, v717);
																		v737 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v730, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v730, 80);
																		v741 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v742 = bsl_r(v730, v741, v718);
																		v743 = i13888049e247ea3d(cx, fp.wrapping_add(37376), v730, v734);
																		(v746, v747, v748, v749, v750) = (v730, 0u32, v719, v720, v721);
																		'l167: loop {
																			'b179: {
																				v751 = any(&v746);
																				if v751 {
																					v760 = clt_r(splat(v747 as u32), v743);
																					v761 = and_r(v746, v760);
																					v762 = any(&v761);
																					if v762 {
																						'b185: {
																							if ((v560 != 0u64)) {
																								{ let b = bits(&v761); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b185;
																							} else {
																								break 'b185;
																							}
																						}
																						'b193: {
																							v772 = i760ec1a3cf3f5f27(cx, fp.wrapping_add(37376), v761, splat64(a0 as u64), v734, splat(v747 as u32));
																							v773 = ceq_r(v772, splat(4294967295u32 as u32));
																							v775 = orr_r(v773, cge_r(v772, v460));
																							v776 = v775;
																							v777 = bic_r(v761, v776);
																							v778 = any(&v777);
																							if v778 {
																								'b196: {
																									v780 = id802ef39316727ca(cx, fp.wrapping_add(47104), v777, a0, v742, v772);
																									v781 = cne_r(v780, splat(4294967295u32 as u32));
																									v782 = v781;
																									v783 = and_r(v777, v782);
																									v784 = any(&v783);
																									if v784 {
																										v792 = fla((fp as u64).wrapping_add(43776), 80);
																										id0c556777846919c(cx, fp.wrapping_add(47104), v783, a0, v780);
																										v794 = fla((fp as u64).wrapping_add(55808), 80);
																										cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v783, 80);
																										v796 = i81d5af49652fed98(cx, fp.wrapping_add(47104), v783, splat64(a0 as u64), v742, v780, v792, v772);
																										v797 = bsl_r(v783, v796, v781);
																										v800 = v797;
																										break 'b196;
																									} else {
																										v800 = v781;
																										break 'b196;
																									}
																								}
																								v802 = bsl_r(v777, ceq_r(v800, R([vdupq_n_u32(0); 1])), v775);
																								v787 = v802;
																								break 'b193;
																							} else {
																								v787 = v775;
																								break 'b193;
																							}
																						}
																						'b202: {
																							v788 = v787;
																							v789 = bic_r(v761, v788);
																							v790 = any(&v789);
																							if v790 {
																								v804 = ifebcdd114b303460(cx, fp.wrapping_add(37376), v789, a0, a1, v44, v438, v772);
																								v806 = bsl_r(v789, ceq_r(v804, R([vdupq_n_u32(0); 1])), v787);
																								v809 = v806;
																								break 'b202;
																							} else {
																								v809 = v787;
																								break 'b202;
																							}
																						}
																						'b209: {
																							v810 = v809;
																							v811 = bic_r(v761, v810);
																							v812 = any(&v811);
																							if v812 {
																								v814 = i80bf709f2affaae3(cx, fp.wrapping_add(37376), v811, a0, a1, v44, v772, (-1i64 as i32));
																								v816 = bsl_r(v811, ceq_r(v814, R([vdupq_n_u32(0); 1])), v809);
																								v819 = v816;
																								break 'b209;
																							} else {
																								v819 = v809;
																								break 'b209;
																							}
																						}
																						'b217: {
																							v820 = v819;
																							v821 = and_r(v761, v820);
																							v822 = bic_r(v761, v821);
																							v823 = bic_r(v822, v748);
																							v824 = any(&v823);
																							if v824 {
																								v826 = i4e54a37914b048f4(cx, fp.wrapping_add(37376), v823, splat64(a0 as u64), a1, v772, v472, a3, a4, v749);
																								v827 = bsl_r(v823, v826, v749);
																								if a2 {
																									v836 = bsl_r(v823, v826, v750);
																									v837 = orr_r(v748, v823);
																									(v830, v831, v832) = (v837, v827, v836);
																									break 'b217;
																								} else {
																									(v830, v831, v832) = (v748, v827, v750);
																									break 'b217;
																								}
																							} else {
																								(v830, v831, v832) = (v748, v749, v750);
																								break 'b217;
																							}
																						}
																						v833 = bic_r(v761, v830);
																						v834 = any(&v833);
																						if v834 {
																							v840 = v747.wrapping_add(1u32);
																							(v746, v747, v748, v749, v750) = (v833, v840, v830, v831, v832);
																							continue 'l167;
																						} else {
																							(v753, v754, v755) = (v830, v831, v832);
																							break 'b179;
																						}
																					} else {
																						(v753, v754, v755) = (v748, v749, v750);
																						break 'b179;
																					}
																				} else {
																					(v753, v754, v755) = (v748, v749, v750);
																					break 'b179;
																				}
																			}
																			v756 = bic_r(v730, v753);
																			v757 = bsl_r(v756, v742, v717);
																			(v716, v717, v718, v719, v720, v721) = (v756, v757, v742, v753, v754, v755);
																			continue 'l151;
																		}
																	} else {
																		break 'b162;
																	}
																} else {
																	break 'b162;
																}
															}
															v724 = bic_r(v686, v719);
															v725 = bsl_r(v724, v720, v721);
															v726 = orr_r(v719, v724);
															(v710, v711, v712) = (v726, v720, v725);
															break 'b152;
														}
													} else {
														(v710, v711, v712) = (v673, v591, v672);
														break 'b152;
													}
												}
												v713 = bic_r(v674, v710);
												v714 = any(&v713);
												if v714 {
													(v845, v846, v847, v848, v849) = (v713, 0u32, v710, v711, v712);
													'l163: loop {
														'b176: {
															v850 = any(&v845);
															if v850 {
																v859 = clt_r(splat(v846 as u32), v460);
																v860 = and_r(v845, v859);
																v861 = any(&v860);
																if v861 {
																	'b184: {
																		if ((v560 != 0u64)) {
																			{ let b = bits(&v860); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v560.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b184;
																		} else {
																			break 'b184;
																		}
																	}
																	'b190: {
																		v871 = id802ef39316727ca(cx, fp.wrapping_add(47104), v860, a0, v438, splat(v846 as u32));
																		v872 = cne_r(v871, splat(4294967295u32 as u32));
																		v873 = v872;
																		v874 = and_r(v860, v873);
																		v875 = any(&v874);
																		if v875 {
																			v877 = fla((fp as u64).wrapping_add(43776), 80);
																			id0c556777846919c(cx, fp.wrapping_add(47104), v874, a0, v871);
																			v879 = fla((fp as u64).wrapping_add(55808), 80);
																			cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v874, 80);
																			v881 = i81d5af49652fed98(cx, fp.wrapping_add(47104), v874, splat64(a0 as u64), v438, v871, v877, splat(v846 as u32));
																			v882 = bsl_r(v874, v881, v872);
																			v885 = v882;
																			break 'b190;
																		} else {
																			v885 = v872;
																			break 'b190;
																		}
																	}
																	'b201: {
																		v886 = ceq_r(v885, R([vdupq_n_u32(0); 1]));
																		v887 = v886;
																		v888 = bic_r(v860, v887);
																		v889 = any(&v888);
																		if v889 {
																			'b203: {
																				v891 = id802ef39316727ca(cx, fp.wrapping_add(47104), v888, a0, v444, splat(v846 as u32));
																				v892 = cne_r(v891, splat(4294967295u32 as u32));
																				v893 = v892;
																				v894 = and_r(v888, v893);
																				v895 = any(&v894);
																				if v895 {
																					v903 = fla((fp as u64).wrapping_add(43776), 80);
																					id0c556777846919c(cx, fp.wrapping_add(47104), v894, a0, v891);
																					v905 = fla((fp as u64).wrapping_add(55808), 80);
																					cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v894, 80);
																					v907 = i81d5af49652fed98(cx, fp.wrapping_add(47104), v894, splat64(a0 as u64), v444, v891, v903, splat(v846 as u32));
																					v908 = bsl_r(v894, v907, v892);
																					v911 = v908;
																					break 'b203;
																				} else {
																					v911 = v892;
																					break 'b203;
																				}
																			}
																			v912 = bsl_r(v888, v911, v886);
																			v898 = v912;
																			break 'b201;
																		} else {
																			v898 = v886;
																			break 'b201;
																		}
																	}
																	'b208: {
																		v899 = v898;
																		v900 = bic_r(v860, v899);
																		v901 = any(&v900);
																		if v901 {
																			v914 = i81a36c54bf9d4ef7(cx, fp.wrapping_add(37376), v900, a0, a1, v44, v438, v846);
																			v916 = bsl_r(v900, ceq_r(v914, R([vdupq_n_u32(0); 1])), v898);
																			v919 = v916;
																			break 'b208;
																		} else {
																			v919 = v898;
																			break 'b208;
																		}
																	}
																	'b214: {
																		v920 = v919;
																		v921 = bic_r(v860, v920);
																		v922 = any(&v921);
																		if v922 {
																			v924 = i5f073065c204a7db(cx, fp.wrapping_add(37376), v921, a0, a1, v44, v846, (-1i64 as i32));
																			v926 = bsl_r(v921, ceq_r(v924, R([vdupq_n_u32(0); 1])), v919);
																			v929 = v926;
																			break 'b214;
																		} else {
																			v929 = v919;
																			break 'b214;
																		}
																	}
																	'b224: {
																		v930 = v929;
																		v931 = and_r(v860, v930);
																		v932 = bic_r(v860, v931);
																		v933 = bic_r(v932, v847);
																		v934 = any(&v933);
																		if v934 {
																			v936 = i4e54a37914b048f4(cx, fp.wrapping_add(37376), v933, splat64(a0 as u64), a1, splat(v846 as u32), v472, a3, a4, v848);
																			v937 = bsl_r(v933, v936, v848);
																			if a2 {
																				v946 = bsl_r(v933, v936, v849);
																				v947 = orr_r(v847, v933);
																				(v940, v941, v942) = (v947, v937, v946);
																				break 'b224;
																			} else {
																				(v940, v941, v942) = (v847, v937, v849);
																				break 'b224;
																			}
																		} else {
																			(v940, v941, v942) = (v847, v848, v849);
																			break 'b224;
																		}
																	}
																	v943 = bic_r(v860, v940);
																	v944 = any(&v943);
																	if v944 {
																		v950 = v846.wrapping_add(1u32);
																		(v845, v846, v847, v848, v849) = (v943, v950, v940, v941, v942);
																		continue 'l163;
																	} else {
																		(v852, v853, v854) = (v940, v941, v942);
																		break 'b176;
																	}
																} else {
																	(v852, v853, v854) = (v847, v848, v849);
																	break 'b176;
																}
															} else {
																(v852, v853, v854) = (v847, v848, v849);
																break 'b176;
															}
														}
														v855 = bic_r(v713, v852);
														v856 = bsl_r(v855, v853, v854);
														v63 = v856;
														break 'b5;
													}
												} else {
													v63 = v712;
													break 'b5;
												}
											}
										} else {
											v63 = v672;
											break 'b5;
										}
									} else {
										v63 = v592;
										break 'b5;
									}
								}
							} else {
								v63 = v491;
								break 'b5;
							}
						} else {
							v63 = v335;
							break 'b5;
						}
					}
				} else {
					v63 = v335;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5f246abaa215eaa(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64382cf9ad868d0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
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
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20992), v8);
	v53 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v8, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v8, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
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
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v8, v97);
			v99 = bic_r(v8, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v111 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v112 = i66e97e4abdc83e73(cx, fp.wrapping_add(20992), v106, v50, v111);
					v113 = v112.wrapping_add(328u64);
					v114 = (((v67 as u64)) as *const u64).read_unaligned();
					(((v113 as u64)) as *mut u64).write_unaligned(v114);
					(((v112.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

/// `ch_maps_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib66b28ff471ff25e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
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

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib67a88eb05344cc2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64_o(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32_o(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16_o(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8_o(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib68568b30ae8b26b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i09e37967ccc0966c(cx, fp.wrapping_add(2560), v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i04c34db089ef8fd6(cx, fp.wrapping_add(2560), v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i40a2cc387650efb4(cx, fp.wrapping_add(2560), v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = idfdba6136cbfc273(cx, fp.wrapping_add(2560), v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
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
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i9b4df6998cc915d6(cx, fp.wrapping_add(2560), v177, a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				if05606fdd7acefd4(cx, fp.wrapping_add(2560), v177, a0, a1, a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = id477045bfe6b41d1(cx, fp.wrapping_add(3584), v177, v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6a51f049ef18e3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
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
			v24 = ie4110da55625581c(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i7e17cbdf209b10e7(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i8f6cdb6751835313(cx, fp.wrapping_add(0), v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `intern_made_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6e2432a80cc5782(cx: Cx) {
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
	i9227f19c4adfe9c5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

