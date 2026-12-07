//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `delta_start`, called.
pub(super) unsafe extern "C" fn i523d1680b3de642a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = if500a8bfd9163f74(cx, fp.wrapping_add(7168), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], v27[0], v27[1]);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i53756064951ef786(cx, fp.wrapping_add(7168), v48[0], v48[1], v42[0], v42[1], v42[2], v42[3]);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i08432e16c3319a64(cx, fp.wrapping_add(0), v6[0], v6[1], v15, a1[0], a1[1]);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `enc_slope`, called.
pub(super) unsafe extern "C" fn i5269d5f49863fabe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v6: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	'b3: {
		v6 = k;
		v17 = clt_r(a2, splat(2u32 as u32));
		v18 = and_r(v6, v17);
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			v22 = fla((fp as u64).wrapping_add(768), 4);
			v23 = fla((fp as u64).wrapping_add(7424), 4);
			{ let v: R<4> = a1; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = fla((fp as u64).wrapping_add(7680), 4);
			{ let v: R<4> = sar64(a1, ((63i64 as i64) as u32) % 64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v29 = fla((fp as u64).wrapping_add(8192), 4);
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v31 = fla((fp as u64).wrapping_add(1792), 4);
			cpyw((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(8192), &v19, 16);
			{ let v: R<4> = a0; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = sar64(a0, ((63i64 as i64) as u32) % 64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v38 = fla((fp as u64).wrapping_add(2304), 4);
			cpyw((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(8192), &v19, 16);
			v40 = fla((fp as u64).wrapping_add(7168), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(1792), &v19, 16);
			v42 = fla((fp as u64).wrapping_add(7680), 4);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(2304), &v19, 16);
			v44 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v45 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v46 = sub64(v44, v45);
			v47 = fla((fp as u64).wrapping_add(7424), 4);
			v48 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v49 = v48;
			v50 = fla((fp as u64).wrapping_add(7936), 4);
			v51 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v53 = sub64(v49, v51);
			v54 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v55 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v57 = lt64(v54, v55);
			v58 = bic_r(v19, v57);
			v62 = sub64(v53, cat_w(bsl_r(v58, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
			v63 = fla((fp as u64).wrapping_add(8704), 4);
			v64 = add64(v63, splat64(0u64 as u64));
			{ let v: R<4> = v46; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v66 = add64(v63, splat64(256u64 as u64));
			{ let v: R<4> = v62; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v68 = fla((fp as u64).wrapping_add(1280), 4);
			cpyw((fp as u64).wrapping_add(1280), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(1280), &v19, 16);
			v72 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v73 = lt64s(v72, splat64((0i64 as i64) as u64));
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v77 = fla((fp as u64).wrapping_add(4096), 4);
			cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v19, 16);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(4096), &v19, 16);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(768), &v19, 16);
			v81 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v82 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v83 = sub64(v81, v82);
			v84 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v85 = v84;
			v86 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v88 = sub64(v85, v86);
			v89 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v90 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v92 = lt64(v89, v90);
			v93 = bic_r(v19, v92);
			v97 = sub64(v88, cat_w(bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
			{ let v: R<4> = v83; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = v97; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v100 = fla((fp as u64).wrapping_add(3584), 4);
			cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v19, 16);
			v103 = fla((fp as u64).wrapping_add(7936), 4);
			cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v19, 16);
			v105 = v73;
			v106 = and_r(v19, v105);
			v107 = bic_r(v19, v105);
			v108 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v109 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v111 = bsl_w(v107, v109, v108);
			v112 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v113 = fla((fp as u64).wrapping_add(8192), 4);
			v114 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v115 = bsl_w(v107, v114, v112);
			v116 = fla((fp as u64).wrapping_add(9216), 4);
			v117 = v111;
			{ let v: R<4> = v117; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = v115; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v122 = fla((fp as u64).wrapping_add(3072), 4);
			cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3072), &v19, 16);
			v126 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v128 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v129 = shl64(v126, (16u64 as u32) % 64);
			v130 = shr64(v126, (48u64 as u32) % 64);
			v132 = shl64(({ let w0 = l64(v130); let w1 = l64(v128); let mut _o = [0u64; 8]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v134 = orr_r(v132, shr64(v129, (32u64 as u32) % 64));
			v135 = { let w0 = l64(v134); let w1 = l64(v128); let mut _o = [0u64; 8]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) };
			v137 = shl64(({ let w0 = l64(v134); let w1 = l64(v128); let mut _o = [0u64; 8]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), (32u64 as u32) % 64);
			v140 = orr_r(v137, and_r(v129, splat64(((4294967295u32 as u64)) as u64)));
			v141 = shl64(v135, (32u64 as u32) % 64);
			v143 = orr_r(v141, ({ let w0 = l64(v140); let w1 = l64(v128); let mut _o = [0u64; 8]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
			v145 = sub64(splat64(0u64 as u64), v143);
			v148 = bsl_w(v19, bsl_w(v107, v143, v145), splat64((0i64 as i64) as u64));
			v151 = v148;
			break 'b3;
		} else {
			v151 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v151;
}

/// `po_cols`, called.
pub(super) unsafe extern "C" fn i534aa2ad62345498(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v195: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v136: R<4>;
	let mut v140: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v130: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v108: bool;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	v1 = k;
	v191 = fla((fp as u64).wrapping_add(0), 4);
	v192 = (fp as u64).wrapping_add(0);
	v193 = a4.wrapping_sub(v192);
	v194 = add64(v191, splat64(v193 as u64));
	v17 = i8056ae950db90588(cx, fp.wrapping_add(12288), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
	{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v193 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v193 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(10752), 4);
	v195 = (fp as u64).wrapping_add(10752);
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v22, v23, v24, v25) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v46 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v47 = clt_r(v46, v17);
				v48 = v47;
				v49 = and_r(v22, v48);
				v50 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v53 = and_r(v47, clt_r(v50, splat(16u32 as u32)));
				v54 = and_r(v22, v53);
				v55 = any(&v54);
				if v55 {
					'b13: {
						v58 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v59 = fla((fp as u64).wrapping_add(11008), 8);
						v60 = (((fp as u64).wrapping_add(10752).wrapping_add(first(&v54) as u64 * 4)) as *const u32).read_unaligned();
						v61 = i493c52bd4c88249d(cx, fp.wrapping_add(12288), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v60, v59[0], v59[1], v59[2], v59[3]);
						v62 = ceq_r(v61, splat(4u32 as u32));
						v65 = orr_r(v62, ceq_r(v61, splat(5u32 as u32)));
						v66 = and_r(v54, v65);
						v67 = bic_r(v54, v65);
						v68 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v71 = bsl_r(v66, orr_r(v23, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v23);
						v72 = any(&v67);
						if v72 {
							'b15: {
								v75 = ceq_r(v61, splat(1u32 as u32));
								v76 = v75;
								v77 = and_r(v67, v76);
								v78 = any(&v77);
								if v78 {
									v85 = ld64n((fp as u64).wrapping_add(11008) as u64);
									v86 = id808138dc425eb3d(cx, fp.wrapping_add(12288), v77[0], v77[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v85[0], v85[1], v85[2], v85[3], a3[0], a3[1], a3[2], a3[3]);
									v87 = bsl_r(v77, v86, v75);
									v90 = v87;
									break 'b15;
								} else {
									v90 = v75;
									break 'b15;
								}
							}
							v91 = v90;
							v92 = and_r(v67, v91);
							v93 = bic_r(v67, v91);
							v94 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v97 = bsl_r(v92, orr_r(v71, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v94.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v71);
							v98 = any(&v93);
							if v98 {
								'b29: {
									v100 = and_r(v93, v76);
									v101 = bic_r(v93, v76);
									v102 = any(&v100);
									if v102 {
										{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v193 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v100, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v193 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b29;
									} else {
										break 'b29;
									}
								}
								v108 = any(&v101);
								if v108 {
									v111 = ceq_r(v61, splat(6u32 as u32));
									v112 = and_r(v101, v111);
									v113 = bic_r(v101, v111);
									v114 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v117 = bsl_r(v112, orr_r(v24, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v114.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v24);
									v118 = ceq_r(v61, splat(0u32 as u32));
									v119 = v118;
									v120 = and_r(v113, v119);
									v121 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v125 = and_r(v118, clt_r(add_r(v121, splat(1u32 as u32)), v17));
									v126 = and_r(v113, v125);
									v127 = bsl_r(v126, splat(1u32 as u32), v25);
									(v81, v82, v83) = (v97, v117, v127);
									break 'b13;
								} else {
									(v81, v82, v83) = (v97, v24, v25);
									break 'b13;
								}
							} else {
								(v81, v82, v83) = (v97, v24, v25);
								break 'b13;
							}
						} else {
							(v81, v82, v83) = (v71, v24, v25);
							break 'b13;
						}
					}
					if v55 {
						v130 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = add_r(v130, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v54, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v22, v23, v24, v25) = (v54, v81, v82, v83);
						continue 'l1;
					} else {
						(v28, v29, v30) = (v83, v81, v82);
						break 'b6;
					}
				} else {
					(v28, v29, v30) = (v25, v23, v24);
					break 'b6;
				}
			} else {
				(v28, v29, v30) = (v25, v23, v24);
				break 'b6;
			}
		}
		'b14: {
			v31 = add64(a0, splat64(180u64 as u64));
			v32 = lda_u32(v31, v1);
			v33 = add64(a1, splat64(24u64 as u64));
			v34 = lda_u64(v33, v1);
			v35 = add64(a1, splat64(32u64 as u64));
			v36 = lda_u64(v35, v1);
			v37 = ifdf9dfffba8812a9(cx, fp.wrapping_add(22016), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v34[0], v34[1], v34[2], v34[3], v36[0], v36[1], v36[2], v36[3], a2[0], a2[1]);
			v38 = i110afaa700282902(cx, fp.wrapping_add(31744), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1], v37[0], v37[1]);
			v39 = fla((fp as u64).wrapping_add(28416), 80);
			v40 = (l64(a0)[first(&v1) & 7] as u64);
			v42 = eq64(a0, splat64(v40 as u64));
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				i802362869314c037(cx, fp.wrapping_add(31744), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v38[0], v38[1]);
				v136 = fla((fp as u64).wrapping_add(40448), 80);
				cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(40448), &v1, 80);
				break 'b14;
			} else {
				i071bde0aa29679b7(cx, fp.wrapping_add(31744), v1[0], v1[1], v40, v38[0], v38[1]);
				v140 = fla((fp as u64).wrapping_add(40448), 80);
				cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(40448), &v1, 80);
				break 'b14;
			}
		}
		v143 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(31744), v1[0], v1[1], v39[0], v39[1], v39[2], v39[3], v37[0], v37[1], c0[0], c0[1]) };
		v144 = lda_u64(a1, v1);
		v146 = lda_u32_o(add64(v144, splat64(440u64 as u64)), v1);
		v149 = eq64(v143, cat_w(v146, R([vdupq_n_u32(0); 2])));
		v150 = and_r(v1, v149);
		v151 = any(&v150);
		if v151 {
			'b28: {
				v153 = ceq_r(v28, splat(0u32 as u32));
				v154 = v153;
				v155 = and_r(v150, v154);
				v156 = any(&v155);
				if v156 {
					'b30: {
						v159 = lda_u64(a1, v155);
						v160 = lda_u32(v31, v155);
						v161 = lda_u64(v33, v155);
						v162 = lda_u64(v35, v155);
						v163 = ifdf9dfffba8812a9(cx, fp.wrapping_add(22016), v155[0], v155[1], a0[0], a0[1], a0[2], a0[3], v161[0], v161[1], v161[2], v161[3], v162[0], v162[1], v162[2], v162[3], a2[0], a2[1]);
						v164 = i110afaa700282902(cx, fp.wrapping_add(31744), v155[0], v155[1], a0[0], a0[1], a0[2], a0[3], v160[0], v160[1], v163[0], v163[1]);
						v165 = (l64(a0)[first(&v155) & 7] as u64);
						v167 = eq64(a0, splat64(v165 as u64));
						v168 = bic_r(v155, v167);
						v169 = any(&v168);
						if v169 {
							i802362869314c037(cx, fp.wrapping_add(31744), v155[0], v155[1], a0[0], a0[1], a0[2], a0[3], v164[0], v164[1]);
							v179 = fla((fp as u64).wrapping_add(40448), 80);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(40448), &v155, 80);
							break 'b30;
						} else {
							i071bde0aa29679b7(cx, fp.wrapping_add(31744), v155[0], v155[1], v165, v164[0], v164[1]);
							v183 = fla((fp as u64).wrapping_add(40448), 80);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(40448), &v155, 80);
							break 'b30;
						}
					}
					v186 = { let c0: R<2> = splat(5u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(31744), v155[0], v155[1], v39[0], v39[1], v39[2], v39[3], v163[0], v163[1], c0[0], c0[1]) };
					v187 = i0f377fce481fa2cc(cx, fp.wrapping_add(12288), v155[0], v155[1], v159[0], v159[1], v159[2], v159[3], v186[0], v186[1], v186[2], v186[3], v17[0], v17[1], v29[0], v29[1], v30[0], v30[1], v195);
					v189 = bsl_r(v155, cne_r(v187, splat(4294967295u32 as u32)), v153);
					v172 = v189;
					break 'b28;
				} else {
					v172 = v153;
					break 'b28;
				}
			}
			v173 = v172;
			v174 = bic_r(v150, v173);
			{ let v = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v193 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v150, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v193 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			return v29;
		} else {
			return v29;
		}
	}
}

/// `ch_insert_patterns`, called.
pub(super) unsafe extern "C" fn i534cded068a0c619(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v51: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v59: bool;
	let mut v56: bool;
	let mut v62: u32;
	let mut v63: u32;
	let mut v321: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v91: u32;
	let mut v98: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v78: u32;
	let mut v113: u32;
	let mut v117: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v125: u32;
	let mut v129: u32;
	let mut v79: bool;
	let mut v149: u32;
	let mut v313: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v146: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v150: bool;
	let mut v155: u32;
	let mut v213: u32;
	let mut v214: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v237: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v185: bool;
	let mut v305: u32;
	let mut v188: u32;
	let mut v195: u32;
	let mut v199: u32;
	let mut v200: bool;
	let mut v250: u32;
	let mut v202: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v231: bool;
	let mut v247: u32;
	let mut v299: u32;
	let mut v234: u32;
	let mut v303: u32;
	let mut v259: u32;
	let mut v269: u32;
	let mut v293: bool;
	let mut v271: u32;
	let mut v296: u32;
	'b4: {
		v4 = k;
		v27 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v34, v35) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v37 = 2784u32.wrapping_add(16u32.wrapping_mul(v34));
					v40 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 != 0u32)) {
						v55 = v35;
						break 'b7;
					} else {
						v59 = i37e018922beacfdc(cx, fp.wrapping_add(7168), v4[0], v4[1], a0, a1, v31, v34);
						if ((0u32 < v44)) {
							(v62, v63) = (0u32, v35);
							'l12: loop {
								'b32: {
									'b21: {
										v69 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v40.wrapping_add(v62))) as u64))) as u64)) as *const u32).read_unaligned();
										v73 = (((a0.wrapping_add(((v69.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
										v74 = v69.wrapping_add(48u32);
										if v59 {
											'b22: {
												v84 = (((a0.wrapping_add(((v69.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v84 == 0u32)) {
													v91 = 0u32;
													break 'b22;
												} else {
													if ((v84 == 2u32)) {
														v91 = 3u32;
														break 'b22;
													} else {
														v98 = (((a0.wrapping_add(((v69.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v98 == 4294967295u32)) {
															v91 = 1u32;
															break 'b22;
														} else {
															v91 = 2u32;
															break 'b22;
														}
													}
												}
											}
											if ((v91 == 3u32)) {
												v78 = v63;
												break 'b32;
											} else {
												break 'b21;
											}
										} else {
											break 'b21;
										}
									}
									ie5ddcd91281e4523(cx, fp.wrapping_add(7168), v4[0], v4[1], a0, v69);
									if ((0u32 < v73)) {
										(v108, v109, v110) = (v74, v63, 0u32);
										'l31: loop {
											'b39: {
												v113 = (((a0.wrapping_add(((v108 as u64))) as u64)) as *const u32).read_unaligned();
												v117 = (((a0.wrapping_add(((v108.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v120 = a0.wrapping_add(((v108.wrapping_add(8u32) as u64)));
												v121 = (((v120 as u64)) as *const u32).read_unaligned();
												v125 = (((a0.wrapping_add(((v108.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v129 = (((a0.wrapping_add(((v108.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v113 == 2u32)) {
													if ((((v125 & 33423360u32)) != 0u32)) {
														v141 = (((a0.wrapping_add(((v108.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
														v142 = (((v120 as u64)) as *const u32).read_unaligned();
														v146 = v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v142))));
														(v152, v153, v154) = (0u32, v146, v109);
														'l42: loop {
															'b54: {
																v155 = 17u32.wrapping_add(v152);
																if ((((v125.wrapping_shr(v155 as u32) & 1u32)) != 0u32)) {
																	v163 = (((a0.wrapping_add(((v153.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v164 = i0c6f143c30c4dfdc(cx, fp.wrapping_add(7168), v4[0], v4[1], a0, v153, v141, 1u32);
																	v166 = (v163 & ((!v164)));
																	if ((v166 != 0u32)) {
																		v178 = (((a0.wrapping_add(((v153.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v182 = (((a0.wrapping_add(((v153.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v185 = i30819898acc6f0ee(cx, fp.wrapping_add(7168), v4[0], v4[1], a0, v27, v29, v178, ((v182 | v166.wrapping_shl(16u32 as u32))));
																		if v185 {
																			v188 = v154.wrapping_add(1u32);
																			v170 = v188;
																			break 'b54;
																		} else {
																			v170 = v154;
																			break 'b54;
																		}
																	} else {
																		v170 = v154;
																		break 'b54;
																	}
																} else {
																	v170 = v154;
																	break 'b54;
																}
															}
															if ((v125.wrapping_shr(v155.wrapping_add(1u32) as u32) == 0u32)) {
																v149 = v170;
																break 'b39;
															} else {
																v195 = (((a0.wrapping_add(((v153.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v199 = v153.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v195))));
																v200 = any(&v4);
																if v200 {
																	v202 = v152.wrapping_add(1u32);
																	if v200 {
																		if ((v202 < 8u32)) {
																			(v152, v153, v154) = (v202, v199, v170);
																			continue 'l42;
																		} else {
																			v149 = v170;
																			break 'b39;
																		}
																	} else {
																		v149 = v170;
																		break 'b39;
																	}
																} else {
																	v149 = v170;
																	break 'b39;
																}
															}
														}
													} else {
														v149 = v109;
														break 'b39;
													}
												} else {
													v149 = v109;
													break 'b39;
												}
											}
											'b51: {
												v150 = any(&v4);
												if v150 {
													'b57: {
														if ((v113 != 5u32)) {
															if ((v113 != 7u32)) {
																if ((v113 != 9u32)) {
																	if ((((v125 & 255u32)) == 255u32)) {
																		if ((v129 != 0u32)) {
																			v231 = i30819898acc6f0ee(cx, fp.wrapping_add(7168), v4[0], v4[1], a0, v27, v29, v117, ((v121 | v129.wrapping_shl(16u32 as u32))));
																			if v231 {
																				v234 = v149.wrapping_add(1u32);
																				v237 = v234;
																				break 'b57;
																			} else {
																				v237 = v149;
																				break 'b57;
																			}
																		} else {
																			v237 = v149;
																			break 'b57;
																		}
																	} else {
																		v237 = v149;
																		break 'b57;
																	}
																} else {
																	v237 = v149;
																	break 'b57;
																}
															} else {
																v237 = v149;
																break 'b57;
															}
														} else {
															v237 = v149;
															break 'b57;
														}
													}
													'b76: {
														if v150 {
															if ((0u32 < v121)) {
																(v239, v240) = (0u32, 0u32);
																'l83: loop {
																	'b100: {
																		'b95: {
																			v247 = (((a0.wrapping_add(((v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v239)))) as u64))) as u64)) as *const u32).read_unaligned();
																			if ((v247 == 1u32)) {
																				break 'b95;
																			} else {
																				if ((v247 == 4u32)) {
																					break 'b95;
																				} else {
																					if ((v247 == 5u32)) {
																						break 'b95;
																					} else {
																						v269 = v240;
																						break 'b100;
																					}
																				}
																			}
																		}
																		v259 = (v240 | 1u32.wrapping_shl(v239 as u32));
																		v269 = v259;
																		break 'b100;
																	}
																	if v150 {
																		v271 = v239.wrapping_add(1u32);
																		if v150 {
																			if ((v271 < v121)) {
																				(v239, v240) = (v271, v269);
																				continue 'l83;
																			} else {
																				v250 = v269;
																				break 'b76;
																			}
																		} else {
																			v250 = v269;
																			break 'b76;
																		}
																	} else {
																		v250 = v269;
																		break 'b76;
																	}
																}
															} else {
																v250 = 0u32;
																break 'b76;
															}
														} else {
															v250 = 0u32;
															break 'b76;
														}
													}
													'b94: {
														if ((v113 == 1u32)) {
															if ((((v125.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																if ((((v125 & 255u32)) == 255u32)) {
																	if ((v250 != 0u32)) {
																		v293 = i30819898acc6f0ee(cx, fp.wrapping_add(7168), v4[0], v4[1], a0, v27, v29, v117, ((v121 | v250.wrapping_shl(16u32 as u32))));
																		if v293 {
																			v296 = v237.wrapping_add(1u32);
																			v299 = v296;
																			break 'b94;
																		} else {
																			v299 = v237;
																			break 'b94;
																		}
																	} else {
																		v299 = v237;
																		break 'b94;
																	}
																} else {
																	v299 = v237;
																	break 'b94;
																}
															} else {
																v299 = v237;
																break 'b94;
															}
														} else {
															v299 = v237;
															break 'b94;
														}
													}
													v303 = v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v121))));
													(v213, v214) = (v303, v299);
													break 'b51;
												} else {
													(v213, v214) = (v108, v149);
													break 'b51;
												}
											}
											if v150 {
												v305 = v110.wrapping_add(1u32);
												if v150 {
													if ((v305 < v73)) {
														(v108, v109, v110) = (v213, v214, v305);
														continue 'l31;
													} else {
														v78 = v214;
														break 'b32;
													}
												} else {
													v78 = v214;
													break 'b32;
												}
											} else {
												v78 = v214;
												break 'b32;
											}
										}
									} else {
										v78 = v63;
										break 'b32;
									}
								}
								v79 = any(&v4);
								if v79 {
									v313 = v62.wrapping_add(1u32);
									if v79 {
										if ((v313 < v44)) {
											(v62, v63) = (v313, v78);
											continue 'l12;
										} else {
											v55 = v78;
											break 'b7;
										}
									} else {
										v55 = v78;
										break 'b7;
									}
								} else {
									v55 = v78;
									break 'b7;
								}
							}
						} else {
							v55 = v35;
							break 'b7;
						}
					}
				}
				v56 = any(&v4);
				if v56 {
					v321 = v34.wrapping_add(1u32);
					if v56 {
						if ((v321 < a1)) {
							(v34, v35) = (v321, v55);
							continue 'l3;
						} else {
							v51 = v55;
							break 'b4;
						}
					} else {
						v51 = v55;
						break 'b4;
					}
				} else {
					v51 = v55;
					break 'b4;
				}
			}
		} else {
			v51 = 0u32;
			break 'b4;
		}
	}
	return v51;
}

/// `wv_adder`, called.
pub(super) unsafe extern "C" fn i5350cd3f57dd4612(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `room_of_room_of_items`'s chunk of every lane.
pub(super) unsafe fn i5353a51408d3b64b(cx: Cx) {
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
	i7f975d08cba14762(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `seq_line`, called.
pub(super) unsafe extern "C" fn i5367753f858fa176(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v47 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
			v48 = bic_r(v42, v47);
			v50 = bsl_r(v42, bsl_r(v48, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v53 = v50;
			break 'b3;
		} else {
			v53 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v43 {
			v57 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
			v58 = bic_r(v42, v57);
			v59 = sub_r(a1, splat(v29 as u32));
			v62 = bsl_r(v42, bsl_r(v58, sub_r(v59, splat(v31 as u32)), v59), splat(0u32 as u32));
			v65 = v62;
			break 'b6;
		} else {
			v65 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v66 = (v33 == 2u32);
		if v66 {
			v68 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v71 = v68;
			break 'b9;
		} else {
			v71 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		if v66 {
			v73 = sub_r(splat(v35 as u32), v71);
			v75 = clt_r(splat(4096u32 as u32), v73);
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v73, splat(4096u32 as u32));
			v80 = v77;
			break 'b12;
		} else {
			v80 = splat(v35 as u32);
			break 'b12;
		}
	}
	v81 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v71.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v87 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v81), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v88 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v53; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v65; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v71; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v80; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v87; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `plan_lines_list_inner`, called.
pub(super) unsafe extern "C" fn i536e27270381bd3b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v10: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u32;
	let mut v124: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v121: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(22016), v10[0], v10[1]);
	v56 = (fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(22016), v10[0], v10[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(22016), v10[0], v10[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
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
			v90 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v10, v97);
			v99 = bic_r(v10, v98);
			v100 = any(&v99);
			if v100 {
				'b14: {
					v103 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = ie1a04c412fb097b9(cx, fp.wrapping_add(22016), v99[0], v99[1], v53, v103);
					v106 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = ie1a04c412fb097b9(cx, fp.wrapping_add(22016), v99[0], v99[1], v53, v106);
					v109 = (((v104.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v111 = 336u32.wrapping_add(1704u32.wrapping_mul(v109));
					if v100 {
						if ((0u32 < v109)) {
							(v114, v115) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v121 = (((v107.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v114)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v121 != 0u32)) {
										(((v107.wrapping_add(((v111.wrapping_add(4u32.wrapping_mul(v115)) as u64))) as u64)) as *mut u32).write_unaligned(v114);
										v142 = v115.wrapping_add(1u32);
										v145 = v142;
										break 'b18;
									} else {
										v145 = v115;
										break 'b18;
									}
								}
								if v100 {
									v147 = v114.wrapping_add(1u32);
									if v100 {
										if ((v147 < v109)) {
											(v114, v115) = (v147, v145);
											continue 'l15;
										} else {
											v124 = v145;
											break 'b14;
										}
									} else {
										v124 = v145;
										break 'b14;
									}
								} else {
									v124 = v145;
									break 'b14;
								}
							}
						} else {
							v124 = 0u32;
							break 'b14;
						}
					} else {
						v124 = 0u32;
						break 'b14;
					}
				}
				(((v107.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v124);
				(((v107.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v107.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `layer_end`, called.
pub(super) unsafe extern "C" fn i53756064951ef786(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i7979ce97031ebdec(cx, fp.wrapping_add(1536), v31[0], v31[1], v20[0], v20[1], v20[2], v20[3]);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32_o(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32_o(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i00cb61208b9ae335(cx, fp.wrapping_add(0), v6[0], v6[1], v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i53a378bc9a26cb44(cx: Cx) {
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
	i7bad6754387c1121(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_outputs`, called.
pub(super) unsafe extern "C" fn i53d069744a92c2b9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u32, a11: u64, a12_0: uint32x4_t, a12_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a12 = R([a12_0, a12_1]);
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v71: u32;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u32;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v152: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v153: R<2>;
	let mut v204: bool;
	let mut v170: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v206: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v253: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v42 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v6, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); i2a47b25f05f615a4(cx, fp.wrapping_add(33280), v47[0], v47[1], a7, a8[0], a8[1], a11, a12[0], a12[1], c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v6, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v71 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), v69));
				v76 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v73), 1);
				v77 = add_r(v76, splat(20u32 as u32));
				v80 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v77), 1);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = any(&v83);
				if v84 {
					v89 = fla((fp as u64).wrapping_add(41728), 288);
					i5f1712bafbdaa39b(cx, fp.wrapping_add(60416), v83[0], v83[1], a0, a1, a4, a7, a8[0], a8[1], a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v91 = fla((fp as u64).wrapping_add(79872), 288);
					cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v83, 288);
					v93 = fla((fp as u64).wrapping_add(51200), 288);
					cpyb((fp as u64).wrapping_add(51200), (fp as u64).wrapping_add(41728), &v83, 288);
					v95 = fla((fp as u64).wrapping_add(10240), 288);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(51200), &v83, 288);
					v97 = { let c0: R<4> = splat64(a5 as u64); let c1: R<4> = splat64(a11 as u64); i7f61d2c010266e06(cx, fp.wrapping_add(33280), v83[0], v83[1], v95[0], v95[1], v95[2], v95[3], c0[0], c0[1], c0[2], c0[3], a9[0], a9[1], c1[0], c1[1], c1[2], c1[3], a12[0], a12[1]) };
					v98 = bsl_r(v83, v97, splat(v54 as u32));
					v99 = orr_r(v53, v83);
					(v102, v103) = (v99, v98);
					break 'b11;
				} else {
					(v102, v103) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v104 = bic_r(v55, v102);
			v105 = any(&v104);
			if v105 {
				'b16: {
					v107 = (((v61 as u64)) as *const u32).read_unaligned();
					v111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v107 as u32), a8), splat(1u32 as u32))));
					v114 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v104, v111), 1);
					v115 = fla((fp as u64).wrapping_add(19712), 176);
					v116 = fla((fp as u64).wrapping_add(25344), 176);
					{ let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a2 as u64); i0bb18e3a6cd5ad5c(cx, fp.wrapping_add(33280), v104[0], v104[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v114[0], v114[1], a3, v39) };
					v118 = fla((fp as u64).wrapping_add(51200), 176);
					cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v104, 176);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(25344), &v104, 176);
					v124 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(0u32 as u32))));
					v127 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v104, v124), 1);
					v128 = v127;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v105 {
								'b30: {
									if ((a10 == 3u32)) {
										v187 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i8c47cf3e60e2d2b2(cx, fp.wrapping_add(33280), v104[0], v104[1], c0[0], c0[1], c0[2], c0[3], v115[0], v115[1], v115[2], v115[3], v128[0], v128[1], v128[2], v128[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
										v188 = lo::<2, 4>(v187);
										v190 = lo::<2, 4>(shr64(v187, (32u64 as u32) % 64));
										v191 = ic6e06e91e21d34d8(cx, fp.wrapping_add(33280), v104[0], v104[1], v115[0], v115[1], v115[2], v115[3], v190[0], v190[1], v188[0], v188[1]);
										(v200, v201, v202, v203) = (v104, v191, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v204 = any(&v200);
												if v204 {
													v209 = cne_r(v201, splat(4294967295u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														v214 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i16bdd1dfd91f251e(cx, fp.wrapping_add(33280), v210[0], v210[1], c0[0], c0[1], c0[2], c0[3], v115[0], v115[1], v115[2], v115[3], v128[0], v128[1], v128[2], v128[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1], v201[0], v201[1]) };
														v215 = v214;
														v216 = and_r(v210, v215);
														v217 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v202);
														v218 = orr_r(v203, v216);
														v219 = bic_r(v210, v218);
														v220 = bic_r(v219, v102);
														v221 = any(&v220);
														if v221 {
															v224 = iba85e1f0b39b09b6(cx, fp.wrapping_add(33280), v220[0], v220[1], v115[0], v115[1], v115[2], v115[3], v190[0], v190[1], v188[0], v188[1], v201[0], v201[1]);
															(v200, v201, v202, v203) = (v220, v224, v217, v218);
															continue 'l29;
														} else {
															v206 = v217;
															break 'b42;
														}
													} else {
														v206 = v202;
														break 'b42;
													}
												} else {
													v206 = v202;
													break 'b42;
												}
											}
											if v105 {
												v227 = and_r(v206, splat(1));
												v228 = add_r(a9, splat(12u32 as u32));
												v231 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v228), 1);
												v237 = cne_r(v227, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v231.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v238 = bic_r(v104, v237);
												v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
												v198 = v239;
												break 'b30;
											} else {
												v198 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v193 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i7d946966e1a969bf(cx, fp.wrapping_add(33280), v104[0], v104[1], c0[0], c0[1], c0[2], c0[3], v115[0], v115[1], v115[2], v115[3], v128[0], v128[1], v128[2], v128[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
										v194 = v193;
										v195 = bic_r(v104, v194);
										v196 = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32));
										v198 = v196;
										break 'b30;
									}
								}
								if v105 {
									'b52: {
										v242 = ceq_r(v198, splat(1u32 as u32));
										v245 = and_r(v242, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v246 = and_r(v104, v245);
										v247 = any(&v246);
										if v247 {
											{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); i2a47b25f05f615a4(cx, fp.wrapping_add(33280), v246[0], v246[1], a7, a8[0], a8[1], a11, a12[0], a12[1], c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v253 = bsl_r(v104, v198, v103);
									v87 = v253;
									break 'b10;
								} else {
									v87 = v103;
									break 'b10;
								}
							} else {
								v87 = v103;
								break 'b10;
							}
						}
					}
				}
				v132 = add_r(a9, splat(24u32 as u32));
				v135 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v132), 1);
				v136 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i8c47cf3e60e2d2b2(cx, fp.wrapping_add(33280), v104[0], v104[1], c0[0], c0[1], c0[2], c0[3], v115[0], v115[1], v115[2], v115[3], v128[0], v128[1], v128[2], v128[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
				v137 = lo::<2, 4>(v136);
				v139 = lo::<2, 4>(shr64(v136, (32u64 as u32) % 64));
				v140 = ic6e06e91e21d34d8(cx, fp.wrapping_add(33280), v104[0], v104[1], v115[0], v115[1], v115[2], v115[3], v139[0], v139[1], v137[0], v137[1]);
				(v147, v148, v149) = (v104, v140, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v150 = any(&v147);
						if v150 {
							v156 = cne_r(v148, splat(4294967295u32 as u32));
							v157 = and_r(v147, v156);
							v158 = any(&v157);
							if v158 {
								'b39: {
									v161 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i16bdd1dfd91f251e(cx, fp.wrapping_add(33280), v157[0], v157[1], c0[0], c0[1], c0[2], c0[3], v115[0], v115[1], v115[2], v115[3], v128[0], v128[1], v128[2], v128[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1], v148[0], v148[1]) };
									v162 = v161;
									v163 = and_r(v157, v162);
									v164 = any(&v163);
									if v164 {
										'b45: {
											if ((a11 != 0u64)) {
												{ let c0: R<2> = add_r(a12, v149); let c1: R<2> = splat((1i64 as i32) as u32); i5f6287f5ee350f73(cx, fp.wrapping_add(33280), v163[0], v163[1], a7, a8[0], a8[1], a11, c0[0], c0[1], c1[0], c1[1], v135[0], v135[1], v148[0], v148[1]) };
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v179 = bsl_r(v163, add_r(v149, splat(1u32 as u32)), v149);
										v170 = v179;
										break 'b39;
									} else {
										v170 = v149;
										break 'b39;
									}
								}
								v171 = bic_r(v157, v102);
								v172 = any(&v171);
								if v172 {
									v181 = iba85e1f0b39b09b6(cx, fp.wrapping_add(33280), v171[0], v171[1], v115[0], v115[1], v115[2], v115[3], v139[0], v139[1], v137[0], v137[1], v148[0], v148[1]);
									(v147, v148, v149) = (v171, v181, v170);
									continue 'l19;
								} else {
									v152 = v170;
									break 'b28;
								}
							} else {
								v152 = v149;
								break 'b28;
							}
						} else {
							v152 = v149;
							break 'b28;
						}
					}
					v153 = bsl_r(v104, v152, v103);
					v87 = v153;
					break 'b10;
				}
			} else {
				v87 = v103;
				break 'b10;
			}
		} else {
			v87 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v87;
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i542c22d9a60b4784(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = i841dbefffa75ffa6(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = i841dbefffa75ffa6(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `runs_get`, called.
pub(super) unsafe extern "C" fn i543c30cebb7cc633(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `cache_open_open_items`'s chunk of every lane.
pub(super) unsafe fn i54447703b46d07a4(cx: Cx) {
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
	i1dc1adeb37b13e0d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_next_step`, called.
pub(super) unsafe extern "C" fn i54480c3d555e7e30(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 368);
			v19 = (fp as u64).wrapping_add(40704);
			v20 = (fp as u64).wrapping_add(52480);
			i297acb71bf87cbcb(cx, fp.wrapping_add(76288), v2[0], v2[1], a0, v14);
			v22 = (fp as u64).wrapping_add(94208);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 368);
			v25 = (fp as u64).wrapping_add(41008);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40984);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40968);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40976);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(64512);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 368);
			v35 = (fp as u64).wrapping_add(20736);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 368), [(v35 as u64); 8], &v2, 368);
			v38 = i38a045319cac6beb(cx, fp.wrapping_add(33792), v2[0], v2[1], v18[0], v18[1], v18[2], v18[3]);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = { let c0: R<2> = splat(v14 as u32); i3208a6120f978add(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, c0[0], c0[1], v43[0], v43[1]) };
							v56 = fla((fp as u64).wrapping_add(40192), 80);
							i071bde0aa29679b7(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, v55[0], v55[1]);
							v58 = fla((fp as u64).wrapping_add(52224), 80);
							cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v51, 80);
							v60 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(43520), v51[0], v51[1], v56[0], v56[1], v56[2], v56[3], v43[0], v43[1], c0[0], c0[1]) };
							v61 = { let c0: R<2> = splat(v14 as u32); i3208a6120f978add(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, c0[0], c0[1], v43[0], v43[1]) };
							i071bde0aa29679b7(cx, fp.wrapping_add(43520), v51[0], v51[1], a0, v61[0], v61[1]);
							cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v51, 80);
							v64 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(43520), v51[0], v51[1], v56[0], v56[1], v56[2], v56[3], v43[0], v43[1], c0[0], c0[1]) };
							v65 = (!a3);
							if v65 {
								v68 = lt64s(splat64(a4 as u64), v60);
								v69 = eq64(splat64(a4 as u64), v60);
								v74 = bsl_r(v51, ceq_r(orr_r(v68, and_r(v69, lt64s(splat64(a5 as u64), v64))), R([vdupq_n_u32(0); 2])), splat(if v65 { u32::MAX } else { 0 }));
								v77 = v74;
								break 'b11;
							} else {
								v77 = splat(if v65 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v78 = v77;
							v79 = and_r(v51, v78);
							v80 = bic_r(v51, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v83 = ceq_r(v44, splat(4294967295u32 as u32));
									v84 = v83;
									v85 = bic_r(v80, v84);
									v86 = any(&v85);
									if v86 {
										v93 = lt64s(v60, v45);
										v94 = eq64(v60, v45);
										v98 = bsl_r(v85, orr_r(v93, and_r(v94, lt64s(v64, v46))), v83);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v83;
										break 'b17;
									}
								}
								v102 = v101;
								v103 = and_r(v80, v102);
								v104 = bsl_r(v103, v43, v44);
								v105 = bsl_w(v103, v60, v45);
								v106 = bsl_w(v103, v64, v46);
								(v89, v90, v91) = (v104, v105, v106);
								break 'b16;
							} else {
								(v89, v90, v91) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v108 = i38a045319cac6beb(cx, fp.wrapping_add(33792), v51[0], v51[1], v18[0], v18[1], v18[2], v18[3]);
							(v42, v43, v44, v45, v46) = (v51, v108, v89, v90, v91);
							continue 'l4;
						} else {
							v40 = v89;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `item_digest`, called.
pub(super) unsafe extern "C" fn i54514c5689774952(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v19: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v20: R<4>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = { let c0: R<2> = splat(v15 as u32); i233f0a9c853e4727(cx, fp.wrapping_add(8704), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
					v30 = i4037287f00aa27c2(cx, fp.wrapping_add(8704), v24[0], v24[1], 0u64, 0u32, v16[0], v16[1], v16[2], v16[3], v28[0], v28[1], v28[2], v28[3]);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		v20 = i37a17a5977486fba(cx, fp.wrapping_add(8704), v2[0], v2[1], 0u64, 0u32, v19[0], v19[1], v19[2], v19[3], 24301u64);
		return v20;
	}
}

