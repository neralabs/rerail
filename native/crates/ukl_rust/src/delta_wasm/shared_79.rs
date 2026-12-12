//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0f4fbda03092dd9(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i4ac2baff543e8ee4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1710e26ee273a6b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(44544);
	ifda0216f638d56dc(cx, fp.wrapping_add(27648), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27648), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27648), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v107 != 0u64)) {
					v112 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v113 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v103, v53, v112);
					i9b75ae5e0299732f(cx, fp.wrapping_add(27648), v103, v113, add_r(splat(336u32 as u32), mul_r(splat(4488u32 as u32), v94)));
					return ;
				} else {
					if v104 {
						v119 = (fp as u64).wrapping_add(19968);
						v120 = (fp as u64).wrapping_add(43008);
						idcfcc2caf6e08b71(cx, fp.wrapping_add(27648), v103, v53, v71, v119.wrapping_sub(v120));
						v123 = fla((fp as u64).wrapping_add(19968), 216);
						v124 = (l64(v123)[first(&v103) & 7] as u64);
						core::ptr::copy((v124 as u64) as *const u8, (v119 as u64) as *mut u8, 216);
						v127 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v103, v53, v127);
						v130 = (((v68.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v131 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v103, v53, v130);
						v133 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v134 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v103, v53, v133);
						ia4cfdb445a1defa6(cx, fp.wrapping_add(27648), v103, v119, v128, v131, v134, v94);
						return ;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `po_estimate`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie192a70f3c3ceb05(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v39: R<4>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v160: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v161: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v152: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v163: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v164: R<4>;
	let mut v113: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v202: u32;
	let mut v141: bool;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	'b3: {
		v3 = k;
		v205 = fla((fp as u64).wrapping_add(0), 4);
		v206 = (fp as u64).wrapping_add(0);
		v207 = a6.wrapping_sub(v206);
		v208 = add64(v205, splat64(v207 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = ie385ffde54c3d04e(cx, fp.wrapping_add(16384), v3, a0, a1, a2);
		{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i90f163f0eccc893d(cx, fp.wrapping_add(16384), v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, 0u32, splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(splat(v42 as u32), v22);
						v57 = and_r(v54, splat(if ((v42 < 16u32)) { u32::MAX } else { 0 }));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v42 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla((fp as u64).wrapping_add(13824), 8);
										v73 = i7921a975c3451c9f(cx, fp.wrapping_add(16384), v68, a0, a1, a2, v42, v72);
										v74 = fla((fp as u64).wrapping_add(15104), 24);
										ic7a5746124833317(cx, fp.wrapping_add(16384), v68, a0, a3, v42, v74);
										v76 = ceq_r(v73, splat(4u32 as u32));
										v78 = orr_r(v76, ceq_r(v73, splat(5u32 as u32)));
										v79 = v78;
										v80 = and_r(v68, v79);
										v81 = any(&v80);
										if v81 {
											v92 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v93 = fla((fp as u64).wrapping_add(14336), 8);
											v94 = i52b7b6837fecd931(cx, fp.wrapping_add(16384), v80, a0, a3, v42, v92, v93);
											v95 = bsl_r(v80, v94, v78);
											v98 = v95;
											break 'b21;
										} else {
											v98 = v78;
											break 'b21;
										}
									}
									'b31: {
										v99 = v98;
										v100 = and_r(v68, v99);
										v101 = bic_r(v68, v99);
										v102 = any(&v100);
										if v102 {
											v104 = fla((fp as u64).wrapping_add(14336), 8);
											v105 = ld64n((fp as u64).wrapping_add(14336) as u64);
											v106 = icbb9f74aa9893f90(cx, fp.wrapping_add(16384), v100, v105, splat64(65536u64 as u64));
											v107 = bsl_w(v100, v106, v43);
											v108 = bsl_r(v100, splat(1u32 as u32), v44);
											(v111, v112) = (v107, v108);
											break 'b31;
										} else {
											(v111, v112) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v113 = any(&v101);
										if v113 {
											'b42: {
												v115 = ld_u64(((fp as u64).wrapping_add(15104)) as *const u8, iota(0), 24);
												v117 = eq64(v115, splat64(0u64 as u64));
												v118 = and_r(v101, v117);
												v119 = bic_r(v101, v117);
												v120 = any(&v118);
												if v120 {
													v134 = i90f163f0eccc893d(cx, fp.wrapping_add(16384), v118, a5, 65536u64);
													v135 = bsl_w(v118, v134, v111);
													v136 = bsl_r(v118, splat(4u32 as u32), v112);
													(v139, v140) = (v135, v136);
													break 'b42;
												} else {
													(v139, v140) = (v111, v112);
													break 'b42;
												}
											}
											v141 = any(&v119);
											if v141 {
												v143 = fla((fp as u64).wrapping_add(15120), 24);
												v144 = ld_u64(((fp as u64).wrapping_add(15120)) as *const u8, iota(0), 24);
												v145 = icbb9f74aa9893f90(cx, fp.wrapping_add(16384), v119, v144, splat64(65536u64 as u64));
												v146 = ld_u64(((fp as u64).wrapping_add(15104)) as *const u8, iota(0), 24);
												v148 = bsl_w(v119, ({ let w0 = l64(v145); let w1 = l64(v146); let mut _o = [0u64; 8]; let mut _m = bits(&v119); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v139);
												v149 = bsl_r(v119, splat(2u32 as u32), v140);
												(v123, v124) = (v148, v149);
												break 'b39;
											} else {
												(v123, v124) = (v139, v140);
												break 'b39;
											}
										} else {
											(v123, v124) = (v111, v112);
											break 'b39;
										}
									}
									v125 = ceq_r(v45, splat(4294967295u32 as u32));
									v128 = orr_r(v125, lt64(v123, v46));
									v129 = and_r(v68, v128);
									v130 = bsl_w(v129, v123, v46);
									v131 = bsl_r(v129, v124, v47);
									v132 = bsl_r(v129, splat(v42 as u32), v45);
									(v84, v85, v86, v87, v88) = (v123, v124, v132, v130, v131);
									break 'b19;
								} else {
									(v84, v85, v86, v87, v88) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v89 = bic_r(v58, v32);
							v90 = any(&v89);
							if v90 {
								v152 = v42.wrapping_add(1u32);
								(v41, v42, v43, v44, v45, v46, v47) = (v89, v152, v84, v85, v86, v87, v88);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v87, v88, v86);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					{ let v = v51; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v34, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					(v158, v159, v160) = (v34, 0u32, v50);
					'l20: loop {
						'b30: {
							v161 = any(&v158);
							if v161 {
								v166 = clt_r(splat(v159 as u32), v22);
								v169 = and_r(v166, splat(if ((v159 < 16u32)) { u32::MAX } else { 0 }));
								v170 = and_r(v158, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v176 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v159 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
										v179 = orr_r(v176, ceq_r(splat(v159 as u32), v52));
										v180 = and_r(v170, v179);
										v181 = bic_r(v170, v180);
										v182 = bic_r(v181, v32);
										v183 = any(&v182);
										if v183 {
											v186 = fla((fp as u64).wrapping_add(13824), 24);
											ic7a5746124833317(cx, fp.wrapping_add(16384), v182, a0, a3, v159, v186);
											v188 = fla((fp as u64).wrapping_add(13832), 24);
											v189 = ld_u64(((fp as u64).wrapping_add(13832)) as *const u8, iota(0), 24);
											v191 = lt64(splat64(1u64 as u64), v189);
											v192 = bic_r(v182, v191);
											v193 = bsl_w(v192, splat64(1u64 as u64), v189);
											v195 = bsl_w(v182, ({ let w0 = l64(v160); let w1 = l64(v193); let mut _o = [0u64; 8]; let mut _m = bits(&v182); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v160);
											v198 = v195;
											break 'b36;
										} else {
											v198 = v160;
											break 'b36;
										}
									}
									v199 = bic_r(v170, v32);
									v200 = any(&v199);
									if v200 {
										v202 = v159.wrapping_add(1u32);
										(v158, v159, v160) = (v199, v202, v198);
										continue 'l20;
									} else {
										v163 = v198;
										break 'b30;
									}
								} else {
									v163 = v160;
									break 'b30;
								}
							} else {
								v163 = v160;
								break 'b30;
							}
						}
						v164 = bsl_w(v34, v163, v33);
						v39 = v164;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie19ea14ffbea8873(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1a31a48af1b5774(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: R<2>;
	'b4: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v19 = v16.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v19)) {
			v22 = 1u32;
			'l3: loop {
				v23 = v22.wrapping_mul(2u32);
				v24 = any(&v1);
				if v24 {
					if ((v23 < v19)) {
						v22 = v23;
						continue 'l3;
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = 1u32;
			break 'b4;
		}
	}
	v27 = ifa284873f6d9837b(cx, fp.wrapping_add(17408), v1, a1, v14, v26, a3);
	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v27, 1, v1, splat64(0u64 as u64));
	return ;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1aeda03339ab5e3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v34: R<2>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v139: R<2>;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v170: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v172: u32;
	let mut v175: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v221: R<2>;
	let mut v242: u32;
	let mut v213: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v244: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v250: bool;
	let mut v230: bool;
	let mut v231: R<2>;
	let mut v234: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v276: u32;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v303: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v305: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: bool;
	let mut v290: u32;
	let mut v322: u32;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v390: u32;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v392: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v295: u32;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v413: u32;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v444: u32;
	let mut v447: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v343: u64;
	let mut v344: u32;
	let mut v423: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v490: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v349: u32;
	let mut v350: bool;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v492: bool;
	let mut v665: R<2>;
	let mut v666: u32;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v639: u32;
	let mut v685: u32;
	let mut v688: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v1092: u64;
	let mut v1093: R<2>;
	let mut v1120: u64;
	let mut v1125: u64;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v735: R<2>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v753: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v512: u32;
	let mut v513: u32;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v755: bool;
	let mut v1148: u64;
	let mut v1149: u32;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1155: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v1084: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v538: bool;
	let mut v758: R<2>;
	let mut v759: u32;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v773: u32;
	let mut v778: u32;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: u32;
	let mut v382: u32;
	let mut v631: u32;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v560: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v812: bool;
	let mut v595: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v607: u32;
	let mut v608: bool;
	let mut v611: R<2>;
	let mut v565: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v815: u64;
	let mut v817: u32;
	let mut v820: R<2>;
	let mut v821: u32;
	let mut v822: R<2>;
	let mut v628: R<2>;
	let mut v618: u64;
	let mut v622: u32;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v570: R<2>;
	let mut v1076: u32;
	let mut v823: bool;
	let mut v629: R<2>;
	let mut v575: R<2>;
	let mut v851: bool;
	let mut v825: R<2>;
	let mut v580: R<2>;
	let mut v855: R<2>;
	let mut v858: R<2>;
	let mut v826: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v837: R<2>;
	let mut v840: u64;
	let mut v841: u32;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: u32;
	let mut v846: R<2>;
	let mut v847: u32;
	let mut v849: R<2>;
	let mut v585: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v886: R<2>;
	let mut v888: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v905: bool;
	let mut v908: R<2>;
	let mut v910: R<2>;
	let mut v915: bool;
	let mut v871: u32;
	let mut v878: R<2>;
	let mut v1042: R<2>;
	let mut v917: u64;
	let mut v919: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: bool;
	let mut v930: R<2>;
	let mut v875: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v1030: R<2>;
	let mut v1031: u32;
	let mut v947: R<2>;
	let mut v937: u64;
	let mut v941: u32;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v882: u32;
	let mut v1032: R<2>;
	let mut v1035: R<2>;
	let mut v1040: R<2>;
	let mut v948: R<2>;
	let mut v951: R<2>;
	let mut v953: R<2>;
	let mut v959: R<2>;
	let mut v1050: u32;
	let mut v960: bool;
	let mut v1058: R<2>;
	let mut v1060: R<4>;
	let mut v1061: R<2>;
	let mut v1071: bool;
	let mut v965: R<2>;
	let mut v967: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v985: R<2>;
	let mut v987: R<2>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<2>;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<2>;
	v34 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(66560);
	ifda0216f638d56dc(cx, fp.wrapping_add(49664), v34, v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v34) & 7] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = ic2c17aa8155b9af3(cx, fp.wrapping_add(49664), v34, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = ib9bd12cf59c960a7(cx, fp.wrapping_add(49664), v34, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v96) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v125 = v124.wrapping_add(360u64);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v127 = (v126 != 0u32);
			if v127 {
				v134 = v127;
				break 'b5;
			} else {
				v131 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v132 = (v131 != 0u32);
				v134 = v132;
				break 'b5;
			}
		}
		if v134 {
			return ;
		} else {
			v139 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v144 = (((v123.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v146 = cge_r(v139, splat(v144 as u32));
			v147 = and_r(v34, v146);
			v148 = bic_r(v34, v147);
			v149 = any(&v148);
			if v149 {
				'b14: {
					v151 = (fp as u64).wrapping_add(26880);
					v152 = (fp as u64).wrapping_add(64512);
					i3fe28fe04fd8f4ed(cx, fp.wrapping_add(49664), v148, v98, v116, v151.wrapping_sub(v152));
					v155 = fla((fp as u64).wrapping_add(26880), 216);
					v156 = (l64(v155)[first(&v148) & 7] as u64);
					core::ptr::copy((v156 as u64) as *const u8, (v151 as u64) as *mut u8, 216);
					v159 = (((v151.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v161 = (((v113.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v162 = if4efe24dd03617c6(cx, fp.wrapping_add(49664), v148, v98, v161);
					v163 = i8ec2556b475f8c26(cx, fp.wrapping_add(49664), v148, v98, v116);
					v165 = (((v162.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v166 = v162.wrapping_add(536u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					if v149 {
						if ((0u32 < v163)) {
							v170 = 0u32;
							'l15: loop {
								'b25: {
									v172 = 2560u32.wrapping_add(24u32.wrapping_mul(v170));
									v175 = (((v162.wrapping_add(((v172 as u64))) as u64)) as *const u32).read_unaligned();
									v179 = (((v162.wrapping_add(((v172.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v183 = (((v162.wrapping_add(((v172.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v183 == 0u32)) {
										if ((v179 > 0u32)) {
											v213 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v175)) as u64))) as u64)) as *const u32).read_unaligned();
											v217 = (((v162.wrapping_add(((v213.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v218 = (v217 != 0u32);
											if v218 {
												v230 = i1b29bb8c80bf4452(cx, fp.wrapping_add(49664), v148, v162, v213);
												v231 = bsl_r(v148, splat(if v230 { u32::MAX } else { 0 }), splat(if v218 { u32::MAX } else { 0 }));
												v221 = v231;
												break 'b25;
											} else {
												v221 = splat(if v218 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v221 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v224 = v162.wrapping_add(((v172.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v148, v225);
								(((v224 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[last(&v148)] as u32));
								if v149 {
									v234 = v170.wrapping_add(1u32);
									if v149 {
										if ((v234 < v163)) {
											v170 = v234;
											continue 'l15;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v186 = v162.wrapping_add(524u64);
					v187 = (((v186 as u64)) as *const u32).read_unaligned();
					v188 = v187.wrapping_add(7u32);
					v191 = ((v188 & ((!7u32)))).wrapping_add(0u32);
					v192 = (fp as u64).wrapping_add(39168);
					v193 = (fp as u64).wrapping_add(52736);
					ia631b9c0f6563cac(cx, fp.wrapping_add(49664), v148, v162, v163, v165, v191, v192.wrapping_sub(v193));
					v196 = fla((fp as u64).wrapping_add(39168), 24);
					v197 = (l64(v196)[first(&v148) & 7] as u64);
					core::ptr::copy((v197 as u64) as *const u8, (v192 as u64) as *mut u8, 24);
					i99019ebbc4f868b0(cx, fp.wrapping_add(49664), v148, v192);
					if v149 {
						if ((0u32 < v163)) {
							v242 = 0u32;
							'l26: loop {
								'b40: {
									v244 = 2560u32.wrapping_add(24u32.wrapping_mul(v242));
									v247 = v162.wrapping_add(((v244.wrapping_add(8u32) as u64)));
									v248 = (((v247 as u64)) as *const u32).read_unaligned();
									v250 = (((v248 & 1u32)) != 0u32);
									if v250 {
										v260 = v162.wrapping_add(((v244 as u64)));
										v261 = (((v260 as u64)) as *const u32).read_unaligned();
										v266 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
										v270 = (((v162.wrapping_add(((v266.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v271 = (((v260 as u64)) as *const u32).read_unaligned();
										v276 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v271)) as u64))) as u64)) as *const u32).read_unaligned();
										v280 = (((v162.wrapping_add(((v276.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v281 = ia8992e41303f5b3f(cx, fp.wrapping_add(49664), v148, v192, v270, v280, true);
										v282 = bsl_r(v148, v281, splat(if v250 { u32::MAX } else { 0 }));
										v285 = v282;
										break 'b40;
									} else {
										v285 = splat(if v250 { u32::MAX } else { 0 });
										break 'b40;
									}
								}
								'b53: {
									v286 = v285;
									v287 = and_r(v148, v286);
									v288 = any(&v287);
									if v288 {
										v290 = (((v247 as u64)) as *const u32).read_unaligned();
										(((v247 as u64)) as *mut u32).write_unaligned(((v290 | 2u32)));
										break 'b53;
									} else {
										break 'b53;
									}
								}
								if v149 {
									v295 = v242.wrapping_add(1u32);
									if v149 {
										if ((v295 < v163)) {
											v242 = v295;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v149 {
						if ((0u32 < v163)) {
							v303 = 0u32;
							'l41: loop {
								'b54: {
									v305 = 2560u32.wrapping_add(24u32.wrapping_mul(v303));
									v308 = v162.wrapping_add(((v305.wrapping_add(12u32) as u64)));
									v309 = (((v308 as u64)) as *const u32).read_unaligned();
									v310 = (v309 == 0u32);
									if v310 {
										v322 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v324 = bsl_r(v148, splat(if ((v322 > 0u32)) { u32::MAX } else { 0 }), splat(if v310 { u32::MAX } else { 0 }));
										v327 = v324;
										break 'b54;
									} else {
										v327 = splat(if v310 { u32::MAX } else { 0 });
										break 'b54;
									}
								}
								'b69: {
									v328 = v327;
									v329 = and_r(v148, v328);
									v330 = any(&v329);
									if v330 {
										v332 = idba5a9ef19ebf973(cx, fp.wrapping_add(49664), v329, v192, v303);
										v333 = bsl_r(v329, v332, v327);
										v336 = v333;
										break 'b69;
									} else {
										v336 = v327;
										break 'b69;
									}
								}
								'b86: {
									v337 = v336;
									v338 = and_r(v148, v337);
									v339 = any(&v338);
									if v339 {
										v343 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v344 = (((v343 as u64)) as *const u32).read_unaligned();
										(((v343 as u64)) as *mut u32).write_unaligned(((v344 | 8u32)));
										break 'b86;
									} else {
										break 'b86;
									}
								}
								'b106: {
									v349 = (((v308 as u64)) as *const u32).read_unaligned();
									v350 = (v349 == 0u32);
									if v350 {
										v355 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v357 = bsl_r(v148, splat(if ((v355 > 0u32)) { u32::MAX } else { 0 }), splat(if v350 { u32::MAX } else { 0 }));
										v360 = v357;
										break 'b106;
									} else {
										v360 = splat(if v350 { u32::MAX } else { 0 });
										break 'b106;
									}
								}
								'b124: {
									v361 = v360;
									v362 = and_r(v148, v361);
									v363 = any(&v362);
									if v363 {
										v365 = ie227932fbc946f34(cx, fp.wrapping_add(49664), v362, v192, v303);
										v366 = bsl_r(v362, v365, v360);
										v369 = v366;
										break 'b124;
									} else {
										v369 = v360;
										break 'b124;
									}
								}
								'b142: {
									v370 = v369;
									v371 = and_r(v148, v370);
									v372 = any(&v371);
									if v372 {
										v376 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v377 = (((v376 as u64)) as *const u32).read_unaligned();
										(((v376 as u64)) as *mut u32).write_unaligned(((v377 | 16u32)));
										break 'b142;
									} else {
										break 'b142;
									}
								}
								if v149 {
									v382 = v303.wrapping_add(1u32);
									if v149 {
										if ((v382 < v163)) {
											v303 = v382;
											continue 'l41;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b52: {
					if v149 {
						if ((0u32 < v163)) {
							v390 = 0u32;
							'l55: loop {
								'b70: {
									v392 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v395 = v162.wrapping_add(((v392.wrapping_add(8u32) as u64)));
									v396 = (((v395 as u64)) as *const u32).read_unaligned();
									if ((((v396 & 8u32)) != 0u32)) {
										(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b70;
									} else {
										v413 = (((v395 as u64)) as *const u32).read_unaligned();
										if ((((v413 & 16u32)) != 0u32)) {
											(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b70;
										} else {
											break 'b70;
										}
									}
								}
								if v149 {
									v423 = v390.wrapping_add(1u32);
									if v149 {
										if ((v423 < v163)) {
											v390 = v423;
											continue 'l55;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
						} else {
							break 'b52;
						}
					} else {
						break 'b52;
					}
				}
				'b66: {
					i99019ebbc4f868b0(cx, fp.wrapping_add(49664), v148, v192);
					if v149 {
						if ((0u32 < v163)) {
							(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l73: loop {
								'b89: {
									v444 = 2560u32.wrapping_add(24u32.wrapping_mul(v432));
									v447 = (((base_on(&v431, (v162.wrapping_add(((v444 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v451 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v455 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v455 != 0u32)) {
										(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
										break 'b89;
									} else {
										v490 = any(&v431);
										if v490 {
											v492 = i1a09a4233aae3ef5(cx, fp.wrapping_add(49664), v431, v192, v432);
											if v490 {
												if ((0u32 < v451)) {
													(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v431, 0u32, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													'l119: loop {
														'b143: {
															'b137: {
																v512 = (((base_on(&v495, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v447.wrapping_add(v496))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v513 = i8bfac2c051e2e0a8(cx, fp.wrapping_add(49664), v495, v162, v512);
																if v492 {
																	if ((v513 == 3u32)) {
																		(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																		break 'b143;
																	} else {
																		break 'b137;
																	}
																} else {
																	break 'b137;
																}
															}
															v538 = any(&v495);
															if v538 {
																'b161: {
																	if ((v513 == 0u32)) {
																		v544 = bsl_r(v495, add_r(v497, splat(1u32 as u32)), v497);
																		(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v544, v498, v499, v500, v501, v502, v503, v504, v505);
																		break 'b161;
																	} else {
																		if ((v513 == 1u32)) {
																			v560 = bsl_r(v495, add_r(v498, splat(1u32 as u32)), v498);
																			(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v560, v499, v500, v501, v502, v503, v504, v505);
																			break 'b161;
																		} else {
																			if ((v513 == 2u32)) {
																				v565 = bsl_r(v495, add_r(v499, splat(1u32 as u32)), v499);
																				(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v565, v500, v501, v502, v503, v504, v505);
																				break 'b161;
																			} else {
																				if ((v513 == 3u32)) {
																					v570 = bsl_r(v495, add_r(v500, splat(1u32 as u32)), v500);
																					(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v570, v501, v502, v503, v504, v505);
																					break 'b161;
																				} else {
																					if ((v513 == 4u32)) {
																						v575 = bsl_r(v495, add_r(v501, splat(1u32 as u32)), v501);
																						(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v575, v502, v503, v504, v505);
																						break 'b161;
																					} else {
																						if ((v513 == 5u32)) {
																							v580 = bsl_r(v495, add_r(v502, splat(1u32 as u32)), v502);
																							(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v580, v503, v504, v505);
																							break 'b161;
																						} else {
																							if ((v513 == 6u32)) {
																								v585 = bsl_r(v495, add_r(v503, splat(1u32 as u32)), v503);
																								(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v585, v504, v505);
																								break 'b161;
																							} else {
																								if ((v513 == 7u32)) {
																									v590 = bsl_r(v495, add_r(v504, splat(1u32 as u32)), v504);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v590, v505);
																									break 'b161;
																								} else {
																									v593 = bsl_r(v495, add_r(v505, splat(1u32 as u32)), v505);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v504, v593);
																									break 'b161;
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b180: {
																	v557 = (v513 == 2u32);
																	if v557 {
																		'b186: {
																			v595 = (fp as u64).wrapping_add(49664);
																			core::ptr::copy((v192 as u64) as *const u8, (v595 as u64) as *mut u8, 24);
																			v597 = v512.wrapping_add(48u32);
																			v598 = (((v595 as u64)) as *const u64).read_unaligned();
																			v602 = (((v598.wrapping_add(((v597.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v603 = (((v595 as u64)) as *const u64).read_unaligned();
																			v607 = (((v603.wrapping_add(((v512.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v608 = (v602 == v607);
																			if v608 {
																				v628 = splat(if v608 { u32::MAX } else { 0 });
																				break 'b186;
																			} else {
																				v618 = (((v595 as u64)) as *const u64).read_unaligned();
																				v622 = (((v618.wrapping_add(((v597.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v625 = ia8992e41303f5b3f(cx, fp.wrapping_add(52224), v495, v595, v602, v607, ((((v622 & 255u32)) == 255u32)));
																				v626 = bsl_r(v495, v625, splat(if v608 { u32::MAX } else { 0 }));
																				v628 = v626;
																				break 'b186;
																			}
																		}
																		v629 = bsl_r(v495, v628, splat(if v557 { u32::MAX } else { 0 }));
																		v611 = v629;
																		break 'b180;
																	} else {
																		v611 = splat(if v557 { u32::MAX } else { 0 });
																		break 'b180;
																	}
																}
																v612 = v611;
																v613 = and_r(v495, v612);
																v615 = bsl_r(v613, add_r(v506, splat(1u32 as u32)), v506);
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v548, v549, v550, v551, v552, v553, v554, v555, v556, v615);
																break 'b143;
															} else {
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																break 'b143;
															}
														}
														v530 = bic_r(v495, v147);
														v531 = any(&v530);
														if v531 {
															v631 = v496.wrapping_add(1u32);
															if v531 {
																if ((v631 < v451)) {
																	(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v530, v631, v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	continue 'l119;
																} else {
																	(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	break 'b89;
																}
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																break 'b89;
															}
														} else {
															(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
															break 'b89;
														}
													}
												} else {
													(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													break 'b89;
												}
											} else {
												(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
												break 'b89;
											}
										} else {
											(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											break 'b89;
										}
									}
								}
								v486 = bic_r(v431, v147);
								v487 = any(&v486);
								if v487 {
									v639 = v432.wrapping_add(1u32);
									if v487 {
										if ((v639 < v163)) {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v486, v639, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485);
											continue 'l73;
										} else {
											(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
											break 'b66;
										}
									} else {
										(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
										break 'b66;
									}
								} else {
									(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
									break 'b66;
								}
							}
						} else {
							(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b66;
						}
					} else {
						(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b66;
					}
				}
				v468 = bic_r(v148, v147);
				v469 = any(&v468);
				if v469 {
					'b94: {
						v648 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v458));
						v650 = add_r(v648, mul_r(splat(4u32 as u32), v459));
						v652 = add_r(v650, mul_r(splat(4u32 as u32), v460));
						v654 = add_r(v652, mul_r(splat(4u32 as u32), v461));
						v656 = add_r(v654, mul_r(splat(4u32 as u32), v462));
						v658 = add_r(v656, mul_r(splat(4u32 as u32), v463));
						v660 = add_r(v658, mul_r(splat(4u32 as u32), v464));
						v662 = add_r(v660, mul_r(splat(4u32 as u32), v465));
						if v469 {
							if ((0u32 < v163)) {
								(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v468, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v466, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l103: loop {
									'b120: {
										v685 = 2560u32.wrapping_add(24u32.wrapping_mul(v666));
										v688 = (((base_on(&v665, (v162.wrapping_add(((v685 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v692 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v696 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v696 != 0u32)) {
											v735 = bsl_r(v665, add_r(v667, splat(1u32 as u32)), v667);
											v736 = i5f3e965d2d8b05fb(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 0u32);
											v737 = lo::<2, 4>(v736);
											v738 = i5f3e965d2d8b05fb(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 1u32);
											v739 = lo::<2, 4>(v738);
											v740 = ceq_r(v668, splat(0u32 as u32));
											v742 = orr_r(v740, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v737.0[r]), vreinterpretq_s32_u32(v669.0[r])); r += 1; } R(_o) }));
											v743 = ceq_r(v737, v669);
											v747 = orr_r(v742, and_r(v743, clt_r(v739, v670)));
											v748 = and_r(v665, v747);
											v749 = bsl_r(v748, v737, v669);
											v750 = bsl_r(v748, v739, v670);
											v751 = bsl_r(v748, splat(v696 as u32), v668);
											(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v735, v751, v749, v750, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
											break 'b120;
										} else {
											v753 = any(&v665);
											if v753 {
												v755 = i1a09a4233aae3ef5(cx, fp.wrapping_add(49664), v665, v192, v666);
												if v753 {
													if ((0u32 < v692)) {
														(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v665, 0u32, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														'l148: loop {
															'b175: {
																'b166: {
																	v773 = v688.wrapping_add(v759);
																	v778 = (((base_on(&v758, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v773)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v782 = (((base_on(&v758, (v162.wrapping_add(((v778.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v783 = v778.wrapping_add(48u32);
																	v784 = i8bfac2c051e2e0a8(cx, fp.wrapping_add(49664), v758, v162, v778);
																	if v755 {
																		if ((v784 == 3u32)) {
																			(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																			break 'b175;
																		} else {
																			break 'b166;
																		}
																	} else {
																		break 'b166;
																	}
																}
																v812 = any(&v758);
																if v812 {
																	v815 = (v778.wrapping_add(8u32) as u64);
																	v817 = (((v162.wrapping_add(v815) as u64)) as *const u32).read_unaligned();
																	(v820, v821, v822) = (v758, 0u32, splat(4294967295u32 as u32));
																	'l185: loop {
																		'b199: {
																			v823 = any(&v820);
																			if v823 {
																				'b202: {
																					v851 = (v821 < 8u32);
																					if v851 {
																						v855 = bsl_r(v820, ceq_r(v822, splat(4294967295u32 as u32)), splat(if v851 { u32::MAX } else { 0 }));
																						v858 = v855;
																						break 'b202;
																					} else {
																						v858 = splat(if v851 { u32::MAX } else { 0 });
																						break 'b202;
																					}
																				}
																				v859 = v858;
																				v860 = and_r(v820, v859);
																				v861 = any(&v860);
																				if v861 {
																					'b220: {
																						if ((v817 != 0u32)) {
																							v871 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v821))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v871 == v817)) {
																								v875 = bsl_r(v860, splat(v821 as u32), v822);
																								v878 = v875;
																								break 'b220;
																							} else {
																								v878 = v822;
																								break 'b220;
																							}
																						} else {
																							v878 = v822;
																							break 'b220;
																						}
																					}
																					v879 = bic_r(v860, v147);
																					v880 = any(&v879);
																					if v880 {
																						v882 = v821.wrapping_add(1u32);
																						(v820, v821, v822) = (v879, v882, v878);
																						continue 'l185;
																					} else {
																						v825 = v878;
																						break 'b199;
																					}
																				} else {
																					v825 = v822;
																					break 'b199;
																				}
																			} else {
																				v825 = v822;
																				break 'b199;
																			}
																		}
																		'b209: {
																			v826 = bic_r(v758, v147);
																			if any(&v826) { (((v162.wrapping_add(((v778.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v825)[last(&v826)] as u32)); }
																			v831 = ceq_r(v825, splat(4294967295u32 as u32));
																			v832 = (v784 == 0u32);
																			v834 = and_r(v831, splat(if v832 { u32::MAX } else { 0 }));
																			v835 = and_r(v826, v834);
																			v837 = bsl_r(v835, add_r(v760, splat(1u32 as u32)), v760);
																			v840 = v162.wrapping_add(((v778.wrapping_add(28u32) as u64)));
																			v841 = (((base_on(&v826, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v843 = cgt_r(splat(v841 as u32), v761);
																			v844 = and_r(v826, v843);
																			v845 = (((base_on(&v844, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v846 = bsl_r(v844, splat(v845 as u32), v761);
																			v847 = i59ea1f512f47d581(cx, fp.wrapping_add(49664), v826, v162, v778);
																			v849 = bsl_r(v826, add_r(v762, splat(v847 as u32)), v762);
																			if v832 {
																				v886 = bsl_r(v826, add_r(v763, splat(1u32 as u32)), v763);
																				v888 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v763));
																				{ let i = words2(v888); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v886, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																				break 'b209;
																			} else {
																				if ((v784 == 1u32)) {
																					v908 = bsl_r(v826, add_r(v764, splat(1u32 as u32)), v764);
																					v910 = add_r(v648, mul_r(splat(4u32 as u32), v764));
																					{ let i = words2(v910); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v908, v765, v766, v767, v768, v769, v770, v771, v772);
																					break 'b209;
																				} else {
																					'b226: {
																						v915 = (v784 == 2u32);
																						if v915 {
																							'b232: {
																								v917 = (fp as u64).wrapping_add(49664);
																								if any(&v826) { core::ptr::copy((v192 as u64) as *const u8, (v917 as u64) as *mut u8, 24); }
																								v919 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v923 = (((base_on(&v826, (v919.wrapping_add(((v783.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v924 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v926 = (((base_on(&v826, (v924.wrapping_add(v815) as u64)) as u64)) as *const u32).read_unaligned();
																								v927 = (v923 == v926);
																								if v927 {
																									v947 = splat(if v927 { u32::MAX } else { 0 });
																									break 'b232;
																								} else {
																									v937 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																									v941 = (((base_on(&v826, (v937.wrapping_add(((v783.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v944 = ia8992e41303f5b3f(cx, fp.wrapping_add(52224), v826, v917, v923, v926, ((((v941 & 255u32)) == 255u32)));
																									v945 = bsl_r(v826, v944, splat(if v927 { u32::MAX } else { 0 }));
																									v947 = v945;
																									break 'b232;
																								}
																							}
																							v948 = bsl_r(v826, v947, splat(if v915 { u32::MAX } else { 0 }));
																							v930 = v948;
																							break 'b226;
																						} else {
																							v930 = splat(if v915 { u32::MAX } else { 0 });
																							break 'b226;
																						}
																					}
																					'b240: {
																						v931 = v930;
																						v932 = and_r(v826, v931);
																						v933 = bic_r(v826, v931);
																						v934 = any(&v932);
																						if v934 {
																							v951 = bsl_r(v932, add_r(v765, splat(1u32 as u32)), v765);
																							v953 = add_r(v650, mul_r(splat(4u32 as u32), v765));
																							{ let i = words2(v953); stj_u32(v932, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v959 = v951;
																							break 'b240;
																						} else {
																							v959 = v765;
																							break 'b240;
																						}
																					}
																					v960 = any(&v933);
																					if v960 {
																						if v915 {
																							v965 = bsl_r(v933, add_r(v766, splat(1u32 as u32)), v766);
																							v967 = add_r(v650, mul_r(splat(4u32 as u32), v766));
																							{ let i = words2(v967); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v965, v767, v768, v769, v770, v771, v772);
																							break 'b209;
																						} else {
																							if ((v784 == 3u32)) {
																								v975 = bsl_r(v933, add_r(v767, splat(1u32 as u32)), v767);
																								v977 = add_r(v652, mul_r(splat(4u32 as u32), v767));
																								{ let i = words2(v977); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v975, v768, v769, v770, v771, v772);
																								break 'b209;
																							} else {
																								if ((v784 == 4u32)) {
																									v985 = bsl_r(v933, add_r(v768, splat(1u32 as u32)), v768);
																									v987 = add_r(v654, mul_r(splat(4u32 as u32), v768));
																									{ let i = words2(v987); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v985, v769, v770, v771, v772);
																									break 'b209;
																								} else {
																									if ((v784 == 5u32)) {
																										v995 = bsl_r(v933, add_r(v769, splat(1u32 as u32)), v769);
																										v997 = add_r(v656, mul_r(splat(4u32 as u32), v769));
																										{ let i = words2(v997); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v995, v770, v771, v772);
																										break 'b209;
																									} else {
																										if ((v784 == 6u32)) {
																											v1005 = bsl_r(v933, add_r(v770, splat(1u32 as u32)), v770);
																											v1007 = add_r(v658, mul_r(splat(4u32 as u32), v770));
																											{ let i = words2(v1007); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v1005, v771, v772);
																											break 'b209;
																										} else {
																											if ((v784 == 7u32)) {
																												v1015 = bsl_r(v933, add_r(v771, splat(1u32 as u32)), v771);
																												v1017 = add_r(v660, mul_r(splat(4u32 as u32), v771));
																												{ let i = words2(v1017); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v1015, v772);
																												break 'b209;
																											} else {
																												v1023 = bsl_r(v933, add_r(v772, splat(1u32 as u32)), v772);
																												v1025 = add_r(v662, mul_r(splat(4u32 as u32), v772));
																												{ let i = words2(v1025); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v1023);
																												break 'b209;
																											}
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v772);
																						break 'b209;
																					}
																				}
																			}
																		}
																		'b223: {
																			v905 = any(&v826);
																			if v905 {
																				if ((0u32 < v782)) {
																					(v1030, v1031) = (splat(v783 as u32), 0u32);
																					'l229: loop {
																						v1032 = add_r(v1030, splat(8u32 as u32));
																						v1035 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v826, v1032), 1);
																						v1040 = bsl_r(v826, add_r(v1030, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1035)))), v1030);
																						if v905 {
																							v1050 = v1031.wrapping_add(1u32);
																							if v905 {
																								if ((v1050 < v782)) {
																									(v1030, v1031) = (v1040, v1050);
																									continue 'l229;
																								} else {
																									v1042 = v1040;
																									break 'b223;
																								}
																							} else {
																								v1042 = v1040;
																								break 'b223;
																							}
																						} else {
																							v1042 = v1040;
																							break 'b223;
																						}
																					}
																				} else {
																					v1042 = splat(v783 as u32);
																					break 'b223;
																				}
																			} else {
																				v1042 = splat(v783 as u32);
																				break 'b223;
																			}
																		}
																		'b243: {
																			'b239: {
																				if ((v784 < 4u32)) {
																					if v755 {
																						break 'b243;
																					} else {
																						break 'b239;
																					}
																				} else {
																					break 'b239;
																				}
																			}
																			if ((v784 >= 4u32)) {
																				v1071 = ide903a289dca9d9c(cx, fp.wrapping_add(49664), v826, v162, v778);
																				if v1071 {
																					break 'b243;
																				} else {
																					(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																					break 'b175;
																				}
																			} else {
																				(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																				break 'b175;
																			}
																		}
																		v1058 = add_r(v1042, splat(12u32 as u32));
																		v1060 = add64(splat64(v162 as u64), cat_w(v1058, R([vdupq_n_u32(0); 2])));
																		v1061 = ld_u32(base_on(&v826, 0u64.wrapping_add((v162 as u64))), ix_on(v826, v1058), 1);
																		{ let i = words2(v1058); stj_u32(v826, orr_r(v1061, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																		break 'b175;
																	}
																} else {
																	(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																	break 'b175;
																}
															}
															v804 = bic_r(v758, v147);
															v805 = any(&v804);
															if v805 {
																v1076 = v759.wrapping_add(1u32);
																if v805 {
																	if ((v1076 < v692)) {
																		(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v804, v1076, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		continue 'l148;
																	} else {
																		(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		break 'b120;
																	}
																} else {
																	(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																	break 'b120;
																}
															} else {
																(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																break 'b120;
															}
														}
													} else {
														(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														break 'b120;
													}
												} else {
													(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
													break 'b120;
												}
											} else {
												(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
												break 'b120;
											}
										}
									}
									v731 = bic_r(v665, v147);
									v732 = any(&v731);
									if v732 {
										v1084 = v666.wrapping_add(1u32);
										if v732 {
											if ((v1084 < v163)) {
												(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v731, v1084, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730);
												continue 'l103;
											} else {
												(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
												break 'b94;
											}
										} else {
											(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
											break 'b94;
										}
									} else {
										(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
										break 'b94;
									}
								}
							} else {
								(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b94;
							}
						} else {
							(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b94;
						}
					}
					v706 = bic_r(v468, v147);
					v707 = any(&v706);
					if v707 {
						'b123: {
							v1092 = v162.wrapping_add(508u64);
							v1093 = i8fba9dbeeecdfbf6(cx, fp.wrapping_add(49664), v706, v162, v163, true, v192);
							(((v1092 as u64)) as *mut u32).write_unaligned((words2(v1093)[last(&v706)] as u32));
							(((v162.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v699)[last(&v706)] as u32));
							(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v700)[last(&v706)] as u32));
							(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v458)[last(&v706)] as u32));
							(((v166 as u64)) as *mut u32).write_unaligned(v167);
							(((v162.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v459)[last(&v706)] as u32));
							(((v162.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v648)[last(&v706)] as u32));
							(((v162.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v460)[last(&v706)] as u32));
							(((v162.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v650)[last(&v706)] as u32));
							(((v162.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v461)[last(&v706)] as u32));
							(((v162.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v652)[last(&v706)] as u32));
							(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v701)[last(&v706)] as u32));
							(((v162.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v466)[last(&v706)] as u32));
							(((v162.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v702)[last(&v706)] as u32));
							v1120 = v162.wrapping_add(576u64);
							(((v1120 as u64)) as *mut u32).write_unaligned((words2(add_r(v462, v463))[last(&v706)] as u32));
							(((v162.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v654)[last(&v706)] as u32));
							v1125 = v162.wrapping_add(592u64);
							(((v1125 as u64)) as *mut u32).write_unaligned((words2(add_r(v464, v465))[last(&v706)] as u32));
							(((v162.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v658)[last(&v706)] as u32));
							(((v162.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned((words2(v467)[last(&v706)] as u32));
							(((v162.wrapping_add(604u64) as u64)) as *mut u32).write_unaligned((words2(v662)[last(&v706)] as u32));
							v1135 = cne_r(v703, splat(0u32 as u32));
							v1136 = and_r(v706, v1135);
							v1137 = any(&v1136);
							if v1137 {
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v703)[last(&v1136)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v704)[last(&v1136)] as i32));
								(((v162.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v705)[last(&v1136)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1148 = v124.wrapping_add(412u64);
						v1149 = (((v186 as u64)) as *const u32).read_unaligned();
						(((v1148 as u64)) as *mut u32).write_unaligned(v1149.wrapping_sub(320u32));
						v1153 = cne_r(v699, splat(0u32 as u32));
						v1154 = and_r(v706, v1153);
						v1155 = any(&v1154);
						if v1155 {
							(((v125 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v703))[last(&v1154)] as u32));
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
		}
	}
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1e0575341a8d21c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i45e9d7666942811f(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = iddf082d677611d29(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ie6c334f13be08b43(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1e0ece3b41e864e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `member_kills_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie21db4617787a845(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = ib0cdc86cb028c362(cx, fp.wrapping_add(3072), v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `ch_aggregates_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie227932fbc946f34(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v127: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v117: R<2>;
	let mut v119: u32;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = (((a0 as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (((v19.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v31 = (((v19.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v26)) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = (((v19.wrapping_add(((v31.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40) = (v2, 1u32, splat(if v18 { u32::MAX } else { 0 }), v6);
	'l1: loop {
		'b4: {
			v41 = i01f3e082559c87f4(cx, fp.wrapping_add(3584), v37, v19, v21, a1, v38);
			if ((v41 == 4294967295u32)) {
				v44 = bsl_r(v37, splat(if false { u32::MAX } else { 0 }), v39);
				v45 = orr_r(v40, v37);
				(v49, v50) = (v45, v44);
				break 'b4;
			} else {
				v47 = any(&v37);
				if v47 {
					v54 = v41.wrapping_add(48u32);
					v58 = (((v19.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v47 {
						if ((0u32 < v58)) {
							(v61, v62, v63, v64, v65) = (v37, splat(v54 as u32), v39, v40, 0u32);
							'l15: loop {
								'b20: {
									v66 = add_r(v62, splat(4u32 as u32));
									v69 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v66), 1);
									v70 = add_r(v62, splat(12u32 as u32));
									v73 = ld_u32(base_on(&v61, 0u64.wrapping_add((v19 as u64))), ix_on(v61, v70), 1);
									v75 = ceq_r(and_r(v73, splat(255u32 as u32)), splat(255u32 as u32));
									v78 = and_r(v75, ceq_r(and_r(v69, splat(2147483648u32 as u32)), splat(0u32 as u32)));
									v79 = v78;
									v80 = and_r(v61, v79);
									v81 = any(&v80);
									if v81 {
										'b21: {
											v88 = ceq_r(v69, splat(v35 as u32));
											v89 = v88;
											v90 = bic_r(v80, v89);
											v91 = any(&v90);
											if v91 {
												v111 = (words2(v69)[first(&v90) & 7] as u32);
												v112 = ia8992e41303f5b3f(cx, fp.wrapping_add(3584), v90, a0, v111, v35, true);
												v113 = bsl_r(v90, v112, v88);
												v116 = v113;
												break 'b21;
											} else {
												v116 = v88;
												break 'b21;
											}
										}
										v117 = bsl_r(v80, v116, v78);
										v94 = v117;
										break 'b20;
									} else {
										v94 = v78;
										break 'b20;
									}
								}
								v95 = v94;
								v96 = and_r(v61, v95);
								v97 = bsl_r(v96, splat(if true { u32::MAX } else { 0 }), v63);
								v98 = orr_r(v64, v96);
								v99 = bic_r(v61, v98);
								v100 = add_r(v62, splat(8u32 as u32));
								v103 = ld_u32(base_on(&v99, 0u64.wrapping_add((v19 as u64))), ix_on(v99, v100), 1);
								v108 = bsl_r(v99, add_r(v62, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v103)))), v62);
								v109 = any(&v99);
								if v109 {
									v119 = v65.wrapping_add(1u32);
									if v109 {
										if ((v119 < v58)) {
											(v61, v62, v63, v64, v65) = (v99, v108, v97, v98, v119);
											continue 'l15;
										} else {
											(v49, v50) = (v98, v97);
											break 'b4;
										}
									} else {
										(v49, v50) = (v98, v97);
										break 'b4;
									}
								} else {
									(v49, v50) = (v98, v97);
									break 'b4;
								}
							}
						} else {
							(v49, v50) = (v40, v39);
							break 'b4;
						}
					} else {
						(v49, v50) = (v40, v39);
						break 'b4;
					}
				} else {
					(v49, v50) = (v40, v39);
					break 'b4;
				}
			}
		}
		v51 = bic_r(v37, v49);
		v52 = any(&v51);
		if v52 {
			v127 = v38.wrapping_add(1u32);
			if v52 {
				(v37, v38, v39, v40) = (v51, v127, v50, v49);
				continue 'l1;
			} else {
				return v50;
			}
		} else {
			return v50;
		}
	}
}

/// `chains_measure_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie26192c70d51e96c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i7b84a6aff9e6f4ab(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie2ba540430162f2d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = ic6ff49ae470d1490(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i5d70744d75a239b9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `phase_pscan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie2d88674c6cd338b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v26: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v113: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v102: u32;
	v3 = k;
	v13 = 0u32;
	v17 = lda_u64(a0, v3);
	v19 = lda_u32_o(add64(v17, splat64(0u64 as u64)), v3);
	(v21, v22, v23) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v34 = clt_r(splat(v22 as u32), v19);
				v35 = and_r(v21, v34);
				v36 = any(&v35);
				if v36 {
					'b11: {
						v39 = add_r(splat(v22 as u32), a2);
						v41 = clt_r(v39, v19);
						v42 = and_r(v35, v41);
						v43 = bic_r(v35, v41);
						v44 = any(&v42);
						if v44 {
							v47 = lda_u64(a0, v42);
							v49 = lda_u32(add64(a0, splat64(52u64 as u64)), v42);
							v54 = lda_u32(add64(v47, cat_w(add_r(v49, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v42);
							v57 = v54;
							break 'b11;
						} else {
							v57 = splat(v13 as u32);
							break 'b11;
						}
					}
					'b16: {
						v58 = bsl_r(v43, splat(0u32 as u32), v57);
						v59 = (fp as u64).wrapping_add(4608);
						v60 = (fp as u64).wrapping_add(8704);
						ibbc9a0705ec8ed6d(cx, fp.wrapping_add(5632), v35, v58, a2, a3, a4, v59.wrapping_sub(v60));
						if v44 {
							'b17: {
								v65 = cne_r(v58, splat(0u32 as u32));
								v66 = and_r(v42, v65);
								v67 = any(&v66);
								if v67 {
									v75 = lda_u64(a0, v66);
									v77 = lda_u32(add64(a0, splat64(56u64 as u64)), v66);
									v78 = fla((fp as u64).wrapping_add(4608), 8);
									v79 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v23, v79))), R([vdupq_n_u32(0); 2]))), v66, v39);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							v88 = lda_u64(a0, v42);
							v90 = lda_u32(add64(a0, splat64(24u64 as u64)), v42);
							v94 = add64(v88, cat_w(add_r(v90, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 2])));
							v95 = fla((fp as u64).wrapping_add(4608), 8);
							v96 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v94, v42, sub_r(add_r(add_r(v23, v96), v58), splat(1u32 as u32)));
							break 'b16;
						} else {
							break 'b16;
						}
					}
					v70 = fla((fp as u64).wrapping_add(4612), 8);
					v71 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v73 = bsl_r(v35, add_r(v23, v71), v23);
					if v36 {
						v102 = v22.wrapping_add(a3);
						(v21, v22, v23) = (v35, v102, v73);
						continue 'l1;
					} else {
						v26 = v73;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		v28 = cne_r(a2, splat(0u32 as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			v105 = lda_u64(a0, v30);
			v107 = lda_u32(add64(a0, splat64(56u64 as u64)), v30);
			sta_u32_o(add64(v105, cat_w(add_r(v107, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 2]))), v30, v19);
			v113 = lda_u64(a0, v30);
			sta_u32_o(add64(v113, splat64(20u64 as u64)), v30, v26);
			v117 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v118 = (v117 as u32);
			v119 = (words2(v26)[first(&v30) & 7] as u32);
			v120 = i768d505d2f4efd5b(cx, fp.wrapping_add(5632), v30, a1, a5, 1u32, v118, v119);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie3410027bfc4f7a3(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i7396acb48c086101(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie346babcab6553d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i682f4450f41c3e7d(cx, fp.wrapping_add(1024), v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

