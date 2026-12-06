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
pub(super) unsafe fn i103991192b1a728c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: i64;
	let mut v34: i64;
	let mut v35: R<2>;
	let mut v243: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v238: u64;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v64: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v95: u64;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v239: u64;
	let mut v107: R<2>;
	let mut v240: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v241: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v180: u64;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v176: R<1>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v245: u64;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v219: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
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
		v243 = (fp as u64).wrapping_add(9472);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v37 = fla((fp as u64).wrapping_add(9728), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v39 = fla((fp as u64).wrapping_add(9984), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v41 = fla((fp as u64).wrapping_add(10240), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v43 = fla((fp as u64).wrapping_add(10496), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v45 = fla((fp as u64).wrapping_add(10752), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v47 = fla((fp as u64).wrapping_add(10880), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v49 = i102c4522b26cae5b(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v50 = fla((fp as u64).wrapping_add(11264), 4);
		v238 = (fp as u64).wrapping_add(11264);
		v51 = if1e0e535834c3920(cx, fp.wrapping_add(15872), v2, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), a3, v238);
		v52 = v27.wrapping_add(1448u32);
		v57 = (((v25.wrapping_add(((v52.wrapping_add(4u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v58 = ceq_r(splat(v57 as u32), v51);
		v59 = v27.wrapping_add(936u32);
		v64 = (((v25.wrapping_add(((v59.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v65 = ia0a6fc57b36b295f(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v66 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
		v67 = v66;
		v68 = and_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i3cfe9ad263237ebd(cx, fp.wrapping_add(25600), v68, a0, v32, v34, a2);
			v72 = i644a3c7a633dea71(cx, fp.wrapping_add(25600), v68, a0, v30, v71, 4u32);
			v73 = i52b4a07ff3b4ea73(cx, fp.wrapping_add(15872), v68, v28, v72);
			v74 = bsl_r(v68, v73, v66);
			v77 = v74;
			break 'b3;
		} else {
			v77 = v66;
			break 'b3;
		}
	}
	'b8: {
		v78 = v77;
		v79 = and_r(v2, v78);
		v80 = any(&v79);
		if v80 {
			'b9: {
				{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v79, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v83 = v58;
				v84 = and_r(v79, v83);
				v85 = bic_r(v79, v83);
				if ((v64 < 65536u64)) {
					v95 = v64;
					break 'b9;
				} else {
					v95 = 65536u64;
					break 'b9;
				}
			}
			{ let v: R<2> = bsl_w(v85, splat64(65536u64 as u64), splat64(v95 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v79, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v79, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v85, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v79, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v101 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			{ let v: R<2> = v101; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v79, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v79, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v103 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v79, 48);
			v89 = v79;
			break 'b8;
		} else {
			v89 = v14;
			break 'b8;
		}
	}
	v90 = bic_r(v2, v89);
	v91 = any(&v90);
	if v91 {
		'b14: {
			v106 = fla((fp as u64).wrapping_add(12544), 4);
			v239 = (fp as u64).wrapping_add(12544);
			v107 = fla((fp as u64).wrapping_add(12800), 4);
			v240 = (fp as u64).wrapping_add(12800);
			v108 = i046929bec2f13ebb(cx, fp.wrapping_add(15872), v90, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v239, v240);
			v109 = ceq_r(v108, splat(4294967295u32 as u32));
			v110 = v109;
			v111 = and_r(v90, v110);
			v112 = any(&v111);
			if v112 {
				v115 = i3cfe9ad263237ebd(cx, fp.wrapping_add(25600), v111, a0, v32, v34, a2);
				v116 = i644a3c7a633dea71(cx, fp.wrapping_add(25600), v111, a0, v30, v115, 5u32);
				v117 = i102c4522b26cae5b(cx, fp.wrapping_add(15872), v111, a0, a1, a2);
				v118 = i067df48eef16ca5c(cx, fp.wrapping_add(15872), v111, v28, v116, v117);
				v120 = bsl_r(v111, cne_r(v118, splat(4294967295u32 as u32)), v109);
				v123 = v120;
				break 'b14;
			} else {
				v123 = v109;
				break 'b14;
			}
		}
		v124 = v123;
		v125 = and_r(v90, v124);
		v126 = fla((fp as u64).wrapping_add(14336), 4);
		cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v125, 48);
		v128 = orr_r(v89, v125);
		v129 = bic_r(v90, v128);
		v130 = any(&v129);
		if v130 {
			'b21: {
				v132 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v134 = cne_r(v132, splat(4294967295u32 as u32));
				v135 = and_r(v129, v134);
				v136 = bic_r(v129, v134);
				v137 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v138 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v139 = bsl_r(v136, v138, v137);
				v140 = fla((fp as u64).wrapping_add(11520), 4);
				v241 = (fp as u64).wrapping_add(11520);
				v141 = i5751fe95cb6ed622(cx, fp.wrapping_add(15872), v129, v49, v51, v241);
				{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v129, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v143 = ica1638c9121bf69d(cx, fp.wrapping_add(15872), v129, a0, v139, 0u64, 0u32);
				{ let v: R<2> = v143; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v129, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v129, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v145 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v146 = add64(v35, splat64(1024u64 as u64));
				v147 = iac6da448260c0291(cx, fp.wrapping_add(15872), v129, splat64(a0 as u64), v139, v141, v145, v243.wrapping_add(1024u64));
				{ let v: R<2> = v147; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v129, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v129, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
				v149 = ia0a6fc57b36b295f(cx, fp.wrapping_add(15872), v129, a0, a1, a2);
				v151 = ceq_r(v149, R([vdupq_n_u32(0); 1]));
				v152 = and_r(v129, v151);
				v153 = any(&v152);
				if v153 {
					'b24: {
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v158 = v58;
						v159 = and_r(v152, v158);
						v160 = any(&v159);
						if v160 {
							'b27: {
								if ((v64 < 65536u64)) {
									v180 = v64;
									break 'b27;
								} else {
									v180 = 65536u64;
									break 'b27;
								}
							}
							{ let v: R<2> = splat64(v180 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v159, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v159, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v159, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v170 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					{ let v = orr_r(v170, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v173 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					{ let v: R<2> = v173; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v152, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v152, 48);
					v176 = orr_r(v128, v152);
					v163 = v176;
					break 'b21;
				} else {
					v163 = v128;
					break 'b21;
				}
			}
			v164 = bic_r(v129, v163);
			v165 = any(&v164);
			if v165 {
				'b32: {
					v184 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					v185 = fla((fp as u64).wrapping_add(13568), 4);
					v245 = (fp as u64).wrapping_add(13568);
					v186 = i911d141dd7bf1132(cx, fp.wrapping_add(15872), v164, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v139, v51, v184, v245);
					v187 = v58;
					v188 = bic_r(v164, v187);
					{ let v: R<2> = bsl_w(v188, v186, splat64(v64 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v191 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					{ let v = bsl_r(v188, v191, splat(7u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v194 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v196 = cne_r(v194, splat(0u32 as u32));
					v197 = and_r(v164, v196);
					v198 = any(&v197);
					if v198 {
						'b33: {
							v201 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v203 = lt64(splat64(65536u64 as u64), v201);
							v204 = and_r(v197, v203);
							v205 = any(&v204);
							if v205 {
								{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v204, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v204, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v219 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						{ let v = orr_r(v219, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v197, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b36: {
					v208 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					{ let v: R<2> = v208; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v210 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v212 = cne_r(v210, splat(0u32 as u32));
					v213 = bic_r(v164, v212);
					v214 = any(&v213);
					if v214 {
						v223 = ia08af26988a323f7(cx, fp.wrapping_add(15872), v213, a0, a1, a2, a3, v186);
						v224 = bsl_w(v213, v223, splat64(18446744073709551615u64 as u64));
						v227 = v224;
						break 'b36;
					} else {
						v227 = splat64(18446744073709551615u64 as u64);
						break 'b36;
					}
				}
				'b39: {
					v229 = ne64(v227, splat64(18446744073709551615u64 as u64));
					v230 = and_r(v164, v229);
					v231 = any(&v230);
					if v231 {
						{ let v: R<2> = v227; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v230, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v230, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						break 'b39;
					} else {
						break 'b39;
					}
				}
				cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v164, 48);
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

/// `delta_work`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i103b8b3bce299b15(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v24: R<1>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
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
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i104261e192956120(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i3da52405010071fc(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1048d6bf6c125b49(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v76: u64;
	let mut v77: i64;
	let mut v78: R<2>;
	let mut v79: i64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v74: R<1>;
	let mut v102: u32;
	let mut v94: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: u32;
	let mut v164: bool;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v179: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v172: R<2>;
	let mut v176: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i15bf03703ceb7254(cx, fp.wrapping_add(12800), v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = id8d9c3bf4f4dc9d5(cx, fp.wrapping_add(12800), v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v67 = cge_r(v36, v24);
									v68 = v67;
									v69 = bic_r(v32, v68);
									v70 = any(&v69);
									if v70 {
										v76 = a0.wrapping_add(24u64);
										v77 = (((v76 as u64)) as *const i64).read_unaligned();
										v78 = sub64(v51, splat64(v77 as u64));
										v79 = (((v76 as u64)) as *const i64).read_unaligned();
										v80 = ge64s(v51, splat64(v79 as u64));
										v82 = and_r(v80, ge64s(v78, splat64((0i64 as i64) as u64)));
										v85 = and_r(v82, lt64s(v78, splat64((4096i64 as i64) as u64)));
										v86 = bic_r(v69, v85);
										v90 = bsl_r(v69, cne_r(bsl_r(v86, splat(4294967295u32 as u32), (lo::<1, 2>(v78))), splat(4294967295u32 as u32)), v67);
										v93 = v90;
										break 'b20;
									} else {
										v93 = v67;
										break 'b20;
									}
								}
								v94 = bsl_r(v32, v93, splat(if v55 { u32::MAX } else { 0 }));
								v73 = v94;
								break 'b18;
							} else {
								v73 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v74 = bsl_r(v32, v73, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v74;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = i943a3875a0a760bb(cx, fp.wrapping_add(12800), v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v63 = ceq_r(a3, splat(0u32 as u32));
					v64 = and_r(v32, v63);
					v65 = any(&v64);
					if v65 {
						(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v102 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v102 != 0u32)) {
						'b27: {
							if v44 {
								v110 = i37532242538c65a1(cx, fp.wrapping_add(12800), v42, a0, v51);
								v113 = v110;
								break 'b27;
							} else {
								v113 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v114 = bsl_w(v43, splat64(0u64 as u64), v113);
						v117 = i8e40625a592b06d0(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(and_r(v114, splat64(65535u64 as u64)))), a3, a4, a5);
						v120 = i8e40625a592b06d0(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(shr64(v114, (16u64 as u32) % 64))), a3, a4, a5);
						v122 = eq64(v114, splat64(1u64 as u64));
						v123 = bic_r(v32, v122);
						v125 = i8e40625a592b06d0(cx, fp.wrapping_add(12800), v32, bsl_r(v123, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v65 {
							v127 = sub_r(v24, splat(v27 as u32));
							v129 = clt_r(v127, splat(a4 as u32));
							v130 = bic_r(v64, v129);
							v132 = cat_w(bsl_r(v130, splat(a4 as u32), v127), R([vdupq_n_u32(0); 1]));
							v133 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v133 as u64), v132))[last(&v64)] as u64));
							if ((v39 == 1u32)) {
								v139 = a0.wrapping_add(40u64);
								v140 = (v117 as u64);
								v143 = v140.wrapping_add((((v120 as u64)).wrapping_shl(16u64 as u32)));
								v144 = (((v139 as u64)) as *const u64).read_unaligned();
								(((v139 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
								v147 = a0.wrapping_add(32u64);
								v148 = (v125 as u64);
								v149 = (((v147 as u64)) as *const u64).read_unaligned();
								(((v147 as u64)) as *mut u64).write_unaligned(v149.wrapping_add(v148));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v65 {
							v156 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v157 = bic_r(v64, v156);
							v159 = bsl_r(v157, splat(v27.wrapping_add(a4) as u32), v24);
							(v162, v163) = (v64, v27);
							'l28: loop {
								v164 = any(&v162);
								if v164 {
									v167 = clt_r(splat(v163 as u32), v159);
									v168 = and_r(v162, v167);
									v169 = any(&v168);
									if v169 {
										v172 = id8d9c3bf4f4dc9d5(cx, fp.wrapping_add(22528), v168, a1, splat(v163 as u32), splat(a2 as u32));
										i279a3a0d5f0bad9e(cx, fp.wrapping_add(22528), v168, a0, v172, 1u64);
										if v169 {
											v176 = v163.wrapping_add(1u32);
											(v162, v163) = (v168, v176);
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
				}
				if v33 {
					v179 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v179);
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

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i106268b4c325164b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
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
					v35 = lda_u8(add64(a0, cat_w(v17, R([vdupq_n_u32(0); 1]))), v29);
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

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1093222ef49d2dd3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = iaaef0555156b2dbf(cx, fp.wrapping_add(9216), v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla((fp as u64).wrapping_add(7168), 32);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v55 = add64(v52, splat64(v54 as u64));
							v57 = iaaef0555156b2dbf(cx, fp.wrapping_add(9216), v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							stj_u64(v46, v57, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v54 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
										continue 'l11;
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
				}
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 32);
				v68 = fla((fp as u64).wrapping_add(8192), 12);
				v69 = iaaea50d24e63fb55(cx, fp.wrapping_add(9216), v46, a0, v66, v67, v68);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v89 = i1a9b9e697edaab4d(cx, fp.wrapping_add(9216), v75, a0, v88);
					v90 = fla((fp as u64).wrapping_add(8196), 12);
					v91 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i6534443ec492d161(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10b206c0ba869a58(cx: Cx) {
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
	i3b74a4a2ee0327d0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10de192aba03824f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v17 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		v21 = (((v15.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (fp as u64).wrapping_add(21248);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v24);
		v26 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v3, v25, v21);
		v28 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v28 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v34);
		v36 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v3, v35, v14, v40);
		v43 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10e5e860a2435aa9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v113: bool;
	let mut v110: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v171: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: u32;
	'b3: {
		v0 = k;
		v177 = fla((fp as u64).wrapping_add(0), 4);
		v178 = (fp as u64).wrapping_add(0);
		v179 = a3.wrapping_sub(v178);
		v180 = add64(v177, splat64(v179 as u64));
		v20 = i14886ae27bb48c63(cx, fp.wrapping_add(29696), v0, a0, a1, a2);
		{ let v = v20; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		sta_u32(a4, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32_o(add64(v24, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		v30 = R([{ let r = 0usize; vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))) }]);
		v31 = lda_u64(v23, v0);
		v34 = lda_u32_o(add64(v31, cat_w(a2, R([vdupq_n_u32(0); 1]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i6e0e2e15b80268d9(cx, fp.wrapping_add(29696), v39, a0, a1, a2);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((fp as u64).wrapping_add(10752), 280);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v58 = add64(a0, splat64(200u64 as u64));
				v59 = lda_u64(v23, v49);
				v63 = lda_u32_o(add64(v59, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v49);
				v64 = fla((fp as u64).wrapping_add(19712), 280);
				v65 = (l64(a0)[first(&v49) & 7] as u64);
				v67 = eq64(a0, splat64(v65 as u64));
				v68 = bic_r(v49, v67);
				v69 = (l64(v53)[first(&v49) & 7] as u64);
				v71 = eq64(v53, splat64(v69 as u64));
				v72 = bic_r(v49, v71);
				v73 = orr_r(v68, v72);
				v74 = (l64(v55)[first(&v49) & 7] as u64);
				v76 = eq64(v55, splat64(v74 as u64));
				v77 = bic_r(v49, v76);
				v78 = orr_r(v73, v77);
				v79 = (l64(v57)[first(&v49) & 7] as u64);
				v81 = eq64(v57, splat64(v79 as u64));
				v82 = bic_r(v49, v81);
				v83 = orr_r(v78, v82);
				v84 = (l64(v58)[first(&v49) & 7] as u64);
				v86 = eq64(v58, splat64(v84 as u64));
				v87 = bic_r(v49, v86);
				v88 = orr_r(v83, v87);
				v89 = any(&v88);
				if v89 {
					iba7082399a580d12(cx, fp.wrapping_add(29696), v49, a0, v53, v55, v57, v58, v63, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v95 = fla((fp as u64).wrapping_add(48640), 280);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(48640), &v49, 280);
					break 'b9;
				} else {
					i2f2abcd3b153afe2(cx, fp.wrapping_add(29696), v49, v65, v69, v74, v79, v84, v63, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v99 = fla((fp as u64).wrapping_add(48640), 280);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(48640), &v49, 280);
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(19712), &v49, 280);
			(v104, v105, v106, v107) = (v49, 0u32, a2, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v108 = any(&v104);
					if v108 {
						'b16: {
							v113 = (v105 < 8u32);
							if v113 {
								v118 = bsl_r(v104, cne_r(R([{ let r = 0usize; vshlq_u32(v30.0[r], vdupq_n_s32(-(((v105 as u32) % 32) as i32))) }]), splat(0u32 as u32)), splat(if v113 { u32::MAX } else { 0 }));
								v121 = v118;
								break 'b16;
							} else {
								v121 = splat(if v113 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v122 = v121;
						v123 = and_r(v104, v122);
						v124 = any(&v123);
						if v124 {
							'b21: {
								v126 = lda_u64(v23, v123);
								v130 = lda_u32(add64(v126, cat_w(add_r(v106, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v123);
								v135 = bsl_r(v123, add_r(v106, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v130)))), v106);
								v138 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v30.0[r], vdupq_n_s32(-(((v105 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v139 = v138;
								v140 = bic_r(v123, v139);
								v141 = any(&v140);
								if v141 {
									v144 = i6e0e2e15b80268d9(cx, fp.wrapping_add(29696), v140, a0, a1, v135);
									v145 = bsl_r(v140, v144, v138);
									v148 = v145;
									break 'b21;
								} else {
									v148 = v138;
									break 'b21;
								}
							}
							'b26: {
								v149 = v148;
								v150 = and_r(v123, v149);
								v151 = bic_r(v123, v150);
								v152 = bic_r(v151, v48);
								v153 = any(&v152);
								if v153 {
									v155 = lda_u32(a4, v152);
									sta_u32(a4, v152, add_r(v155, splat(1u32 as u32)));
									v158 = i14886ae27bb48c63(cx, fp.wrapping_add(29696), v152, v52, a1, v135);
									v159 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v161 = clt_r(v158, v159);
									v162 = and_r(v152, v161);
									v163 = any(&v162);
									if v163 {
										{ let v = v158; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v162, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v179 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
										v171 = bsl_r(v162, v135, v107);
										v166 = v171;
										break 'b26;
									} else {
										v166 = v107;
										break 'b26;
									}
								} else {
									v166 = v107;
									break 'b26;
								}
							}
							v167 = bic_r(v123, v48);
							v168 = any(&v167);
							if v168 {
								v174 = v105.wrapping_add(1u32);
								(v104, v105, v106, v107) = (v167, v174, v135, v166);
								continue 'l10;
							} else {
								v110 = v166;
								break 'b15;
							}
						} else {
							v110 = v107;
							break 'b15;
						}
					} else {
						v110 = v107;
						break 'b15;
					}
				}
				v111 = bsl_r(v49, v110, splat(4294967295u32 as u32));
				v92 = v111;
				break 'b8;
			}
		} else {
			v92 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v92;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110d7c4e7bd2aa3f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	'b5: {
		v1 = k;
		v7 = (fp as u64).wrapping_add(3072);
		v8 = (fp as u64).wrapping_add(11008);
		i37e753e8603cd89d(cx, fp.wrapping_add(25600), v1, a0, 32u32);
		v10 = (fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = ie779435d4b3fa457(cx, fp.wrapping_add(25600), v1, v7);
		if ((v13 >= 2u64)) {
			if ((((a1 as u64)) <= v13)) {
				v20 = (fp as u64).wrapping_add(19200);
				v21 = (fp as u64).wrapping_add(21248);
				i83007982d7f54159(cx, fp.wrapping_add(25600), v1, v7, a1);
				v23 = (fp as u64).wrapping_add(38912);
				core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
				core::ptr::copy((v23 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				v27 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v27 == 5u32)) {
					v38 = (fp as u64).wrapping_add(23552);
					core::ptr::copy((v20 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v31 = (fp as u64).wrapping_add(19200);
	i535d78371f887d89(cx, fp.wrapping_add(25600), v1, v7);
	v33 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	v35 = (fp as u64).wrapping_add(23552);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
	return ;
}

/// `drop_parts_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11118dc3ff44c63f(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i5cd8a0a2d5800413(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1134e30e0bc4595c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i113bc4c254bed53d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v3, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v3, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `po_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i113e2214740efc80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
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
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v337: u64;
	let mut v119: R<2>;
	let mut v328: u64;
	let mut v121: R<2>;
	let mut v331: u64;
	let mut v123: R<2>;
	let mut v334: u64;
	let mut v125: R<2>;
	let mut v339: u64;
	let mut v127: R<2>;
	let mut v330: u64;
	let mut v129: R<2>;
	let mut v333: u64;
	let mut v131: R<2>;
	let mut v336: u64;
	let mut v133: R<2>;
	let mut v329: u64;
	let mut v135: R<2>;
	let mut v332: u64;
	let mut v137: R<2>;
	let mut v335: u64;
	let mut v139: R<2>;
	let mut v338: u64;
	let mut v151: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v278: bool;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v280: R<1>;
	let mut v196: u32;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v316: u32;
	let mut v319: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v324: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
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
			v96 = fla((fp as u64).wrapping_add(10240), 64);
			v97 = fla((fp as u64).wrapping_add(12288), 4);
			i0850f2b7d90758e4(cx, fp.wrapping_add(20480), v93, a0, a1, a3, a2, a5, v47);
			v99 = fla((fp as u64).wrapping_add(31232), 64);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(31232), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v53, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 1]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla((fp as u64).wrapping_add(14848), 4);
			v337 = (fp as u64).wrapping_add(14848);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v119 = fla((fp as u64).wrapping_add(15104), 4);
			v328 = (fp as u64).wrapping_add(15104);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v121 = fla((fp as u64).wrapping_add(15360), 4);
			v331 = (fp as u64).wrapping_add(15360);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v123 = fla((fp as u64).wrapping_add(15616), 4);
			v334 = (fp as u64).wrapping_add(15616);
			{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v125 = fla((fp as u64).wrapping_add(16128), 4);
			v339 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v127 = fla((fp as u64).wrapping_add(16384), 4);
			v330 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v129 = fla((fp as u64).wrapping_add(16640), 4);
			v333 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(16896), 4);
			v336 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(17152), 4);
			v329 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(17408), 4);
			v332 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(17664), 4);
			v335 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v139 = fla((fp as u64).wrapping_add(17920), 4);
			v338 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v93, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				i6931c4e21c51adc1(cx, fp.wrapping_add(20480), v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = i209131494922b1d3(cx, fp.wrapping_add(20480), v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v328, v329, splat64(a2 as u64), false, v330);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = i209131494922b1d3(cx, fp.wrapping_add(20480), v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v331, v332, splat64(a2 as u64), false, v333);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 1]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 1])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						i3b2db4800fbce8f6(cx, fp.wrapping_add(20480), v188, a2, v49);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v188, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v188, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v196 = 3u32;
						break 'b20;
					} else {
						v196 = v32;
						break 'b20;
					}
				}
				v197 = any(&v189);
				if v197 {
					'b30: {
						v199 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v200 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v201 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v202 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v203 = clt_r(v199, v201);
						v204 = ceq_r(v199, v201);
						v208 = orr_r(v203, and_r(v204, lt64(v200, v202)));
						v209 = bic_r(v189, v208);
						v210 = bsl_r(v209, splat(0u32 as u32), splat(1u32 as u32));
						v211 = and_r(v189, v208);
						v212 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v213 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v214 = bsl_w(v209, v213, v212);
						v215 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v216 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]);
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v228 = if5da3d5a5da37f56(cx, fp.wrapping_add(20480), v222, shr64(v226, (16u64 as u32) % 64), v116);
							v230 = bsl_r(v222, ge64(v228, splat64(250u64 as u64)), v220);
							v233 = v230;
							break 'b30;
						} else {
							v233 = v220;
							break 'b30;
						}
					}
					'b33: {
						v234 = v233;
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v240 = i958fea5dde229196(cx, fp.wrapping_add(20480), v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v241 = bsl_r(v235, v240, v233);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v233;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v189, v245);
						v247 = any(&v246);
						if v247 {
							v249 = i209131494922b1d3(cx, fp.wrapping_add(20480), v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v334, v335, splat64(a2 as u64), false, v336);
							v250 = bsl_r(v246, v249, v244);
							v253 = v250;
							break 'b36;
						} else {
							v253 = v244;
							break 'b36;
						}
					}
					'b39: {
						v254 = v253;
						v255 = and_r(v189, v254);
						v256 = any(&v255);
						if v256 {
							v258 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]);
							v259 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v260 = clt_r(v258, v217);
							v261 = ceq_r(v258, v217);
							v265 = bsl_r(v255, orr_r(v260, and_r(v261, lt64(v259, v214))), v253);
							v268 = v265;
							break 'b39;
						} else {
							v268 = v253;
							break 'b39;
						}
					}
					v269 = v268;
					v270 = and_r(v189, v269);
					v271 = bsl_r(v270, splat(2u32 as u32), v210);
					v272 = bsl_r(v270, splat(5u32 as u32), v219);
					v273 = i209131494922b1d3(cx, fp.wrapping_add(20480), v189, splat64(a0 as u64), v96, v107, v271, v337, v338, splat64(a2 as u64), true, v339);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
		v155 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v152, 1, v93, shr64(v155, (16u64 as u32) % 64));
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
		v161 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v158, 1, v93, shr64(v161, (16u64 as u32) % 64));
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
		v171 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(8 * r)) }]);
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v168, 1, v93, v171);
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
		v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v173), 1);
		v177 = add_r(v47, splat(48u32 as u32));
		(v275, v276, v277) = (v93, 0u32, v177);
		'l11: loop {
			'b19: {
				v278 = any(&v275);
				if v278 {
					v293 = add_r(v47, splat(24u32 as u32));
					v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v275, v293), 1);
					v298 = clt_r(splat(v276 as u32), v296);
					v299 = and_r(v275, v298);
					v300 = any(&v299);
					if v300 {
						v303 = add_r(v277, splat(8u32 as u32));
						v306 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v299, v303), 1);
						v311 = bsl_r(v299, add_r(v277, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v306)))), v277);
						v312 = bic_r(v299, v92);
						v313 = any(&v312);
						if v313 {
							v316 = v276.wrapping_add(1u32);
							(v275, v276, v277) = (v312, v316, v311);
							continue 'l11;
						} else {
							v280 = v311;
							break 'b19;
						}
					} else {
						v280 = v277;
						break 'b19;
					}
				} else {
					v280 = v277;
					break 'b19;
				}
			}
			'b27: {
				v281 = add_r(v280, splat(12u32 as u32));
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 1])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = iffe8305ac513f9f1(cx, fp.wrapping_add(20480), v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v319 = iffe8305ac513f9f1(cx, fp.wrapping_add(20480), v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words1(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words1(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v324 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words1(v281); stj_u32(v93, orr_r(v324, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1167a6e8f5835de5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v30: u64;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 368);
					v22 = fla((fp as u64).wrapping_add(37632), 368);
					v23 = fla((fp as u64).wrapping_add(49408), 368);
					if v12 {
						i12b1d164e3362e19(cx, fp.wrapping_add(73216), v1, a0, splat(a1 as u32));
						v26 = fla((fp as u64).wrapping_add(91136), 368);
						cpyb((fp as u64).wrapping_add(49408), (fp as u64).wrapping_add(91136), &v1, 368);
						break 'b8;
					} else {
						i5b811087219a0c20(cx, fp.wrapping_add(73216), v1, v8, a1);
						v30 = (fp as u64).wrapping_add(91136);
						cpy(at((fp as u64).wrapping_add(49408), iota(0), 368), [(v30 as u64); 8], &v1, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49408), &v1, 368);
				v34 = fla((fp as u64).wrapping_add(37936), 368);
				stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
				v36 = fla((fp as u64).wrapping_add(37912), 368);
				stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
				v38 = fla((fp as u64).wrapping_add(37896), 368);
				stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 368)) as *mut u8);
				v40 = fla((fp as u64).wrapping_add(37904), 368);
				stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(37904)).wrapping_add(j as u64 * 368)) as *mut u8);
				v42 = fla((fp as u64).wrapping_add(61440), 4);
				v44 = fla((fp as u64).wrapping_add(18176), 4);
				cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37632), &v1, 368);
				v47 = ic9aa805bd7720dc1(cx, fp.wrapping_add(30720), v1, v21);
				v18 = v47;
				break 'b5;
			}
		} else {
			v16 = i33bc8891ca4d5d28(cx, fp.wrapping_add(0), v1, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

