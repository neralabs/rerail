//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rg_bounds`, called.
pub(super) unsafe extern "C" fn id96ae974d279d356(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<2>;
	let mut v98: R<4>;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: R<4>;
	let mut v13: i64;
	let mut v14: i64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: bool;
	let mut v51: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: bool;
	let mut v89: bool;
	'b5: {
		v1 = k;
		v98 = fla((fp as u64).wrapping_add(0), 4);
		v99 = (fp as u64).wrapping_add(0);
		v100 = a3.wrapping_sub(v99);
		v101 = add64(v98, splat64(v100 as u64));
		v102 = fla((fp as u64).wrapping_add(0), 4);
		v103 = (fp as u64).wrapping_add(0);
		v104 = a4.wrapping_sub(v103);
		v105 = add64(v102, splat64(v104 as u64));
		v13 = (9223372036854775808u64 as i64);
		v14 = (9223372036854775807u64 as i64);
		v15 = a1;
		v16 = bic_r(v1, v15);
		v18 = ceq_r(a0, splat(2u32 as u32));
		v19 = bic_r(v16, v18);
		v21 = ceq_r(a0, splat(3u32 as u32));
		v22 = bic_r(v19, v21);
		v24 = ceq_r(a0, splat(4u32 as u32));
		v25 = bic_r(v22, v24);
		v29 = bsl_r(v16, bsl_r(v19, bsl_r(v22, bsl_r(v25, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
		{ let v: R<4> = splat64(v13 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v: R<4> = splat64(v14 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v33 = ceq_r(v29, splat(2u32 as u32));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v33);
		v36 = any(&v34);
		if v36 {
			'b6: {
				v39 = eq64(a2, splat64(v13 as u64));
				v40 = and_r(v34, v39);
				v41 = bic_r(v34, v39);
				v42 = any(&v40);
				if v42 {
					{ let v: R<4> = splat64(v14 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v40, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v40, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v: R<4> = splat64(v13 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v40, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v40, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v51 = any(&v41);
			if v51 {
				{ let v: R<4> = sub64(a2, splat64((1i64 as i64) as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v41, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v41, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v45 = any(&v35);
	if v45 {
		'b13: {
			v58 = ceq_r(v29, splat(3u32 as u32));
			v59 = and_r(v35, v58);
			v60 = bic_r(v35, v58);
			v61 = any(&v59);
			if v61 {
				{ let v: R<4> = a2; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v59, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v59, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				break 'b13;
			} else {
				break 'b13;
			}
		}
		v67 = any(&v60);
		if v67 {
			'b20: {
				v70 = ceq_r(v29, splat(4u32 as u32));
				v71 = and_r(v60, v70);
				v72 = bic_r(v60, v70);
				v73 = any(&v71);
				if v73 {
					'b21: {
						v77 = eq64(a2, splat64(v14 as u64));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							{ let v: R<4> = splat64(v14 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v78, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v78, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v: R<4> = splat64(v13 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v78, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v78, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v104 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v89 = any(&v79);
					if v89 {
						{ let v: R<4> = add64(a2, splat64((1i64 as i64) as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v79, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v79, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b20;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			v83 = any(&v72);
			if v83 {
				{ let v: R<4> = a2; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v72, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v72, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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

/// `intern_made_hash_items_inner`, called.
pub(super) unsafe extern "C" fn id97b63c636b8c205(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v8: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v8[0], v8[1], v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7680), 176);
	v54 = (l64(v53)[first(&v8) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v8, v57);
	v59 = bic_r(v8, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if ((v44 == 0u32)) {
				v65 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
				v67 = i8de33ad058794304(cx, fp.wrapping_add(27136), v59[0], v59[1], v65);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v60 {
				if ((0u32 < v46)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v59, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v59, ceq_r(v119, R([vdupq_n_u32(0); 2])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v59, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v59, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v140 = v137.wrapping_add(0u64);
								v141 = (((v140 as u64)) as *const u32).read_unaligned();
								v142 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v110[0], v110[1], v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v140 as u64)) as *const u32).read_unaligned();
								v146 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v110[0], v110[1], v138, v145);
								v148 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v149 = v144.wrapping_sub(v148);
								v152 = v149;
								break 'b25;
							} else {
								v152 = v43;
								break 'b25;
							}
						}
						v154 = (words2(bsl_r(v132, splat(0u32 as u32), splat(v152 as u32)))[first(&v59) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v59[0], v59[1], v87, v154);
						if v60 {
							v157 = v80.wrapping_add(1u32);
							if v60 {
								if ((v157 < v46)) {
									v80 = v157;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v59[0], v59[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe extern "C" fn id9921ddf320f807a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i91b5824c94e72cdd(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_xpasses_more`, called.
pub(super) unsafe extern "C" fn id996edf2a66cee62(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v61: bool;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: u64;
	let mut v57: u32;
	let mut v59: bool;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(48128);
		i5e64a34832f4e649(cx, fp.wrapping_add(28160), v2[0], v2[1], a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(28160), v2[0], v2[1], a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(31232);
		i155a4e818b410361(cx, fp.wrapping_add(28160), v2[0], v2[1], v21, v18, v22.wrapping_sub(v23));
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = ifb64803d849ff25c(cx, fp.wrapping_add(28160), v2[0], v2[1], a0, v28);
		v30 = (fp as u64).wrapping_add(28160);
		core::ptr::copy((v22 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v61 = false;
			break 'b3;
		} else {
			core::ptr::copy((v22 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v39 = (((v30 as u64)) as *const u64).read_unaligned();
			v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v42 = i90ff884150ceea2a(cx, fp.wrapping_add(28160), v2[0], v2[1], v27, 24u32, v41);
			v43 = (fp as u64).wrapping_add(26112);
			v44 = (fp as u64).wrapping_add(37888);
			ib68f0ded0148774c(cx, fp.wrapping_add(28160), v2[0], v2[1], v13, v43.wrapping_sub(v44));
			v47 = (((v43 as u64)) as *const u32).read_unaligned();
			v48 = (fp as u64).wrapping_add(26880);
			ib68f0ded0148774c(cx, fp.wrapping_add(28160), v2[0], v2[1], v13, v48.wrapping_sub(v44));
			v52 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v53 = v47.wrapping_add(v52);
			core::ptr::copy((v22 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v55 = (((v30 as u64)) as *const u64).read_unaligned();
			v57 = (((v55.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v59 = i90ff884150ceea2a(cx, fp.wrapping_add(28160), v2[0], v2[1], v27, 32u32, v53.wrapping_mul(v57));
			if v42 {
				v61 = v42;
				break 'b3;
			} else {
				v61 = v59;
				break 'b3;
			}
		}
	}
	return v61;
}

/// `wv_gw_at`, called.
pub(super) unsafe extern "C" fn id9976f4e0f3e60f0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	v3 = k;
	v10 = add64(a0, splat64(320u64 as u64));
	v11 = lda_u32(v10, v3);
	v12 = lda_u32(v10, v3);
	v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v12));
	v16 = lda_u32(add64(a0, splat64(324u64 as u64)), v3);
	v19 = add_r(v14, mul_r(mul_r(splat(8u32 as u32), v16), v11));
	return add_r(v19, mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), a1), splat(a2 as u32))));
}

/// `merge_ixplaces_inner`, called.
pub(super) unsafe extern "C" fn id9ac7ae5e6ffef0a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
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
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(73216);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56320), v6[0], v6[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(56320), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56320), v6[0], v6[1], v60);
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
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v106 = fla((fp as u64).wrapping_add(19968), 216);
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(76288);
				i767a4e028e321af8(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v68, v71, false, v107.wrapping_sub(v108));
				v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v113 = v68.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = ifb64803d849ff25c(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v114);
				v116 = fla((fp as u64).wrapping_add(33792), 64);
				v117 = (fp as u64).wrapping_add(33792);
				v118 = (fp as u64).wrapping_add(59392);
				i7489e3539928ab5c(cx, fp.wrapping_add(56320), v103[0], v103[1], v115, v112[0], v112[1], v117.wrapping_sub(v118));
				v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v123 = (((v113 as u64)) as *const u32).read_unaligned();
				v124 = ifb64803d849ff25c(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v123);
				v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = ifb64803d849ff25c(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v126);
				v128 = fla((fp as u64).wrapping_add(56320), 64);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v130 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
				v133 = fla((fp as u64).wrapping_add(38144), 104);
				v134 = (fp as u64).wrapping_add(38144);
				v135 = (fp as u64).wrapping_add(70144);
				{ let c0: R<4> = splat64(v127 as u64); if90de104be2fec94(cx, fp.wrapping_add(56320), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v106[0], v106[1], v106[2], v106[3], v132[0], v132[1], v134.wrapping_sub(v135)) };
				v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v142 = fla((fp as u64).wrapping_add(44800), 20);
				v143 = (fp as u64).wrapping_add(44800);
				v144 = (fp as u64).wrapping_add(66048);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(56320), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v143.wrapping_sub(v144));
				v147 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
				v148 = fla((fp as u64).wrapping_add(45568), 20);
				v149 = (fp as u64).wrapping_add(45568);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(56320), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v149.wrapping_sub(v144));
				v153 = ld_u32(((fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v154 = add_r(v147, v153);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v156 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v158 = lda_u32_o(add64(v156, splat64(4u64 as u64)), v103);
				v161 = clt_r(v94, mul_r(v154, v158));
				v162 = and_r(v103, v161);
				v163 = any(&v162);
				if v163 {
					v166 = fla((fp as u64).wrapping_add(46336), 288);
					v167 = (fp as u64).wrapping_add(46336);
					v168 = (fp as u64).wrapping_add(81408);
					{ let c0: R<4> = splat64(v124 as u64); ib624155ff5af1793(cx, fp.wrapping_add(56320), v162[0], v162[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v167.wrapping_sub(v168)) };
					v172 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v162);
					v174 = cne_r(v172, splat(0u32 as u32));
					v175 = bic_r(v162, v174);
					{ let c0: R<4> = splat64(v124 as u64); let c1: R<2> = bsl_r(v175, v139, v141); ic45f47cd48a5b696(cx, fp.wrapping_add(56320), v162[0], v162[1], c0[0], c0[1], c0[2], c0[3], v133[0], v133[1], v133[2], v133[3], v166[0], v166[1], v166[2], v166[3], c1[0], c1[1], v94[0], v94[1]) };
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

/// `merge_passes_again_inner`, called.
pub(super) unsafe extern "C" fn id9c30d8f1a0b2429(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v36: R<2>;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v100: R<2>;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v111: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v117: R<2>;
	let mut v112: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v148: R<4>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v160: u32;
	let mut v179: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v173: u32;
	let mut v176: u32;
	v6 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v47 = 0u32;
	v48 = 0u64;
	v50 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7680);
	v57 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7680), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v6, v64);
	v66 = bic_r(v6, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if v67 {
				if ((0u32 < v50)) {
					(v71, v72, v73) = (0u32, splat(v47 as u32), splat64(v48 as u64));
					'l8: loop {
						'b13: {
							v79 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v85 = v80.wrapping_add((((32u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
							v86 = (((v85 as u64)) as *const u32).read_unaligned();
							v87 = (v86 == 0u32);
							if v87 {
								v100 = splat(if v87 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v111 = splat(if v98 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v107 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v109 = bsl_r(v66, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v111 = v109;
										break 'b18;
									}
								}
								v112 = bsl_r(v66, v111, splat(if v87 { u32::MAX } else { 0 }));
								v100 = v112;
								break 'b13;
							}
						}
						'b19: {
							v101 = v100;
							v102 = and_r(v66, v101);
							v103 = any(&v102);
							if v103 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v102[0], v102[1], v80, 0u32);
								v117 = v102;
								break 'b19;
							} else {
								v117 = v36;
								break 'b19;
							}
						}
						'b24: {
							v118 = bic_r(v66, v117);
							v119 = bic_r(v118, v65);
							v120 = any(&v119);
							if v120 {
								'b25: {
									v125 = a1.wrapping_add((((v71.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
									v128 = a2.wrapping_add(((v71.wrapping_mul(v55) as u64)));
									v129 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v56 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
									v131 = (fp as u64).wrapping_add(34816);
									v132 = (fp as u64).wrapping_add(66560);
									i5e64a34832f4e649(cx, fp.wrapping_add(46592), v119[0], v119[1], v129, v125, v128, false, v131.wrapping_sub(v132));
									v136 = (((v131.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
									v137 = bsl_r(v119, splat(v136 as u32), v72);
									v138 = v125.wrapping_add(4u64);
									v139 = (((v138 as u64)) as *const u32).read_unaligned();
									v140 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v119[0], v119[1], v129, v139);
									v141 = v136;
									v142 = (fp as u64).wrapping_add(43776);
									v143 = (fp as u64).wrapping_add(49664);
									i155a4e818b410361(cx, fp.wrapping_add(46592), v119[0], v119[1], v140, v141, v142.wrapping_sub(v143));
									v147 = (((v142.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
									v148 = bsl_w(v119, splat64(v147 as u64), v73);
									v149 = (((v138 as u64)) as *const u32).read_unaligned();
									v150 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v119[0], v119[1], v129, v149);
									v151 = v147;
									v152 = i90ff884150ceea2a(cx, fp.wrapping_add(46592), v119[0], v119[1], v151, 12u32, v141);
									if v152 {
										v160 = 1u32;
										break 'b25;
									} else {
										v160 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v85 as u64)) as *mut u32).write_unaligned(v160);
									if v152 {
										v166 = v80.wrapping_add((((160u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
										v167 = (((v166 as u64)) as *const u32).read_unaligned();
										(((v166 as u64)) as *mut u32).write_unaligned(v167.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v152 {
										v173 = i14b39da117275d02(cx, fp.wrapping_add(20480), v119[0], v119[1], v56, v125, v128, v80, v81);
										v176 = v173;
										break 'b37;
									} else {
										v176 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v119[0], v119[1], v80, v176);
								(v155, v156) = (v137, v148);
								break 'b24;
							} else {
								(v155, v156) = (v72, v73);
								break 'b24;
							}
						}
						if v67 {
							v179 = v71.wrapping_add(1u32);
							if v67 {
								if ((v179 < v50)) {
									(v71, v72, v73) = (v179, v155, v156);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v67 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v66[0], v66[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `chains_scan`'s chunk of every lane.
pub(super) unsafe fn id9d1f2bed0605e0f(cx: Cx) {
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
	i0ad1a0318b7aaefd(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `src_of`, called.
pub(super) unsafe extern "C" fn id9df9530f0998517(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v116: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v5[0], v5[1], a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v5[0], v5[1], a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = fla((fp as u64).wrapping_add(19968), 216);
		v66 = add64(splat64(a4 as u64), v65);
		v67 = add64(v66, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v40 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v64 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v5[0], v5[1], a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v5[0], v5[1], a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					i10cec5a8fecb85f6(cx, fp.wrapping_add(27136), v5[0], v5[1], a0, v94, v97.wrapping_sub(v98));
					v101 = fla((fp as u64).wrapping_add(14592), 80);
					v102 = (l64(v101)[first(&v5) & 7] as u64);
					core::ptr::copy((v102 as u64) as *const u8, (v97 as u64) as *mut u8, 80);
					v105 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v107 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v109 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v110 = v107.wrapping_sub(v105);
					v111 = i163d3be5934b6f52(cx, fp.wrapping_add(27136), v5[0], v5[1], v97);
					v113 = v95.wrapping_add(v110.wrapping_add(v111));
					v114 = any(&v5);
					if v114 {
						v139 = v96.wrapping_add(1u32);
						if v114 {
							v142 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v139 < v142)) {
								(v94, v95, v96) = (v109, v113, v139);
								continue 'l11;
							} else {
								v116 = v113;
								break 'b12;
							}
						} else {
							v116 = v113;
							break 'b12;
						}
					} else {
						v116 = v113;
						break 'b12;
					}
				}
			} else {
				v116 = 0u32;
				break 'b12;
			}
		}
		v117 = fla((fp as u64).wrapping_add(19968), 216);
		v118 = add64(splat64(a4 as u64), v117);
		v119 = add64(v118, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v89 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v49 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v51 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v53 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v116 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	}
}

/// `consolidate_passes_items_n`, called.
pub(super) unsafe extern "C" fn ida1d5f671aeccf60(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i5e64a34832f4e649(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v2[0], v2[1], v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `po_walk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ida273a82df7a663f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7: bool, a8: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v7: R<2>;
	let mut v742: R<4>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v747: u64;
	let mut v748: u64;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: R<4>;
	let mut v21: R<2>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v59: u32;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v65: R<2>;
	let mut v71: bool;
	let mut v104: bool;
	let mut v73: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v129: bool;
	let mut v695: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v704: u32;
	let mut v705: R<2>;
	let mut v702: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v706: u64;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v716: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v325: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v302: R<2>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v272: u32;
	let mut v328: bool;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v330: R<2>;
	let mut v734: u32;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v341: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v246: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v258: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v419: R<4>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v370: u32;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<4>;
	let mut v650: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v656: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v657: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v662: R<4>;
	let mut v665: R<2>;
	let mut v669: R<4>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v679: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v685: R<4>;
	let mut v687: R<4>;
	let mut v689: R<4>;
	let mut v691: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v609: u32;
	let mut v490: R<4>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v539: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v552: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v562: R<2>;
	let mut v553: R<2>;
	let mut v593: R<2>;
	let mut v596: R<4>;
	let mut v598: R<4>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v566: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v564: R<2>;
	let mut v591: R<2>;
	'b4: {
		v7 = k;
		v742 = fla((fp as u64).wrapping_add(0), 4);
		v743 = (fp as u64).wrapping_add(0);
		v744 = a4.wrapping_sub(v743);
		v745 = add64(v742, splat64(v744 as u64));
		v746 = fla((fp as u64).wrapping_add(0), 4);
		v747 = (fp as u64).wrapping_add(0);
		v748 = a5.wrapping_sub(v747);
		v749 = add64(v746, splat64(v748 as u64));
		v750 = fla((fp as u64).wrapping_add(0), 4);
		v751 = (fp as u64).wrapping_add(0);
		v752 = a8.wrapping_sub(v751);
		v753 = add64(v750, splat64(v752 as u64));
		v21 = R([vdupq_n_u32(0); 2]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v45 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v46 = add64(a1, splat64(52u64 as u64));
		v47 = lda_u32(v46, v7);
		v49 = ceq_r(v47, splat(64u32 as u32));
		v50 = bic_r(v7, v49);
		v51 = lda_u32(v46, v50);
		v55 = bsl_w(v50, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v51, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v59 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v59 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v65 = add_r(v45, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v65, splat(4u32.wrapping_mul(v59) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v71 = any(&v7);
				if v71 {
					v73 = v59.wrapping_add(1u32);
					if v71 {
						if ((v73 < 64u32)) {
							v59 = v73;
							continue 'l3;
						} else {
							(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v104 = any(&v81);
			if v104 {
				v110 = ne64(v82, v55);
				v111 = and_r(v81, v110);
				v112 = any(&v111);
				if v112 {
					(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v111, 0u32, v82, v83, v84, v85, v86, v87, v88, v89, v90, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v129 = any(&v117);
							if v129 {
								v144 = lda_u32(v46, v117);
								v146 = clt_r(splat(v118 as u32), v144);
								v147 = and_r(v117, v146);
								v148 = any(&v147);
								if v148 {
									'b38: {
										v151 = (v118 as u64);
										v155 = ne64(and_r(shr64(v119, (v151 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v156 = and_r(v147, v155);
										v157 = bic_r(v147, v156);
										v158 = bic_r(v157, v120);
										v159 = any(&v158);
										if v159 {
											'b44: {
												v162 = fla((fp as u64).wrapping_add(15104), 4);
												v163 = { let c0: R<2> = splat(v118 as u32); i5750f2fda983e0a6(cx, fp.wrapping_add(22016), v158[0], v158[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v119[0], v119[1], v119[2], v119[3], v162[0], v162[1], v162[2], v162[3]) };
												v164 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v165 = ceq_r(v164, splat(0u32 as u32));
												v166 = v165;
												v167 = bic_r(v158, v166);
												v168 = any(&v167);
												if v168 {
													v184 = { let c0: R<2> = splat(v118 as u32); ie28a158fb11eab10(cx, fp.wrapping_add(22016), v167[0], v167[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v119[0], v119[1], v119[2], v119[3]) };
													v186 = bsl_r(v167, ceq_r(v184, R([vdupq_n_u32(0); 2])), v165);
													v189 = v186;
													break 'b44;
												} else {
													v189 = v165;
													break 'b44;
												}
											}
											v190 = v189;
											v191 = and_r(v158, v190);
											v192 = orr_r(v156, v191);
											v193 = bic_r(v158, v192);
											v194 = bic_r(v193, v120);
											v195 = any(&v194);
											if v195 {
												v197 = fla((fp as u64).wrapping_add(15360), 48);
												{ let c0: R<2> = splat(v118 as u32); ic5883e199a9607a6(cx, fp.wrapping_add(36864), v194[0], v194[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v119[0], v119[1], v119[2], v119[3], v197[0], v197[1], v197[2], v197[3]) };
												v200 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v202 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v204 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v206 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v207 = bsl_w(v194, v200, v121);
												v208 = bsl_w(v194, v202, v122);
												v209 = bsl_r(v194, v204, v123);
												v210 = bsl_r(v194, v206, v124);
												v212 = ceq_r(v210, splat(0u32 as u32));
												v213 = and_r(v194, v212);
												v214 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v125);
												v215 = orr_r(v120, v213);
												v216 = bic_r(v194, v192);
												v217 = bic_r(v216, v215);
												v218 = any(&v217);
												if v218 {
													'b70: {
														v221 = ib75bd64a34c586c6(cx, fp.wrapping_add(22016), v217[0], v217[1], v197[0], v197[1], v197[2], v197[3], v126[0], v126[1], v126[2], v126[3], v127[0], v127[1], v127[2], v127[3]);
														v222 = bsl_w(v217, v221, v126);
														v223 = ge64(splat64(4294967295u64 as u64), v127);
														v226 = and_r(v223, ge64(splat64(4294967295u64 as u64), v207));
														v227 = and_r(v217, v226);
														v229 = shr64(mul64(v127, v207), (16u64 as u32) % 64);
														v230 = bic_r(v217, v192);
														v231 = bic_r(v230, v227);
														v232 = any(&v231);
														if v232 {
															v236 = ge64(v127, v207);
															v237 = bic_r(v231, v236);
															v238 = bsl_w(v237, v207, v127);
															v239 = bsl_w(v237, v127, v207);
															v241 = { let c0: R<4> = shr64(v238, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(23552), v231[0], v231[1], c0[0], c0[1], c0[2], c0[3], v239[0], v239[1], v239[2], v239[3]) };
															v242 = bsl_w(v231, v241, v229);
															v245 = v242;
															break 'b70;
														} else {
															v245 = v229;
															break 'b70;
														}
													}
													'b82: {
														v246 = bsl_w(v217, v245, v127);
														if a7 {
															v251 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v118 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v251, v217, and_r(v209, splat(0xff)));
															v254 = add_r(v45, splat(152u32 as u32));
															v258 = add64(a6, cat_w(add_r(v254, splat(4u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 2])));
															v260 = lt64(splat64(4294967295u64 as u64), v208);
															v261 = bic_r(v217, v260);
															sta_u32(v258, v217, bsl_r(v261, (lo::<2, 4>(v208)), splat(4294967295u32 as u32)));
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v269 = bsl_w(v217, orr_r(v119, splat64(1u64.wrapping_shl(v151 as u32) as u64)), v119);
													v270 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v128);
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v269, v207, v208, v209, v210, v214, v222, v246, v270);
													break 'b38;
												} else {
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v119, v207, v208, v209, v210, v214, v126, v127, v128);
													break 'b38;
												}
											} else {
												(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
												break 'b38;
											}
										} else {
											(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
											break 'b38;
										}
									}
									v181 = bic_r(v147, v171);
									v182 = any(&v181);
									if v182 {
										v272 = v118.wrapping_add(1u32);
										(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v181, v272, v172, v171, v173, v174, v175, v176, v177, v178, v179, v180);
										continue 'l16;
									} else {
										(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v171, v180, v173, v174, v172, v177, v178, v179, v175, v176);
										break 'b26;
									}
								} else {
									(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
									break 'b26;
								}
							} else {
								(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
								break 'b26;
							}
						}
						'b41: {
							v141 = bic_r(v111, v131);
							v142 = any(&v141);
							if v142 {
								v275 = v132;
								v276 = and_r(v141, v275);
								v277 = bic_r(v141, v276);
								v278 = bic_r(v277, v131);
								v279 = any(&v278);
								if v279 {
									v304 = fla((fp as u64).wrapping_add(15104), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
									v306 = fla((fp as u64).wrapping_add(15112), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
									v308 = bsl_w(v278, splat64(0u64 as u64), v91);
									v309 = fla((fp as u64).wrapping_add(15120), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
									v311 = bsl_w(v278, splat64(0u64 as u64), v133);
									v312 = fla((fp as u64).wrapping_add(15128), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
									v314 = bsl_w(v278, splat64(0u64 as u64), v92);
									v315 = fla((fp as u64).wrapping_add(15136), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
									v317 = bsl_w(v278, splat64(0u64 as u64), v134);
									v318 = fla((fp as u64).wrapping_add(15144), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
									v320 = bsl_r(v278, splat(0u32 as u32), v93);
									v321 = fla((fp as u64).wrapping_add(15148), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
									(v325, v326, v327) = (v278, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l47: loop {
										'b59: {
											v328 = any(&v325);
											if v328 {
												v332 = lda_u32(v46, v325);
												v333 = clt_r(splat(v326 as u32), v332);
												v336 = and_r(v333, ceq_r(v327, R([vdupq_n_u32(0); 2])));
												v337 = and_r(v325, v336);
												v338 = any(&v337);
												if v338 {
													'b71: {
														v341 = (v326 as u64);
														v344 = eq64(and_r(shr64(v135, (v341 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v345 = v344;
														v346 = and_r(v337, v345);
														v347 = any(&v346);
														if v347 {
															v350 = { let c0: R<2> = splat(v326 as u32); i3d784a9d3f163ac6(cx, fp.wrapping_add(22016), v346[0], v346[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
															v351 = bsl_r(v346, v350, v344);
															v354 = v351;
															break 'b71;
														} else {
															v354 = v344;
															break 'b71;
														}
													}
													'b83: {
														v355 = v354;
														v356 = and_r(v337, v355);
														v357 = any(&v356);
														if v357 {
															v359 = { let c0: R<2> = splat(v326 as u32); ie28a158fb11eab10(cx, fp.wrapping_add(22016), v356[0], v356[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v135[0], v135[1], v135[2], v135[3]) };
															v360 = bsl_r(v356, v359, v354);
															v363 = v360;
															break 'b83;
														} else {
															v363 = v354;
															break 'b83;
														}
													}
													v364 = v363;
													v365 = and_r(v337, v364);
													v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v327);
													v367 = bic_r(v337, v131);
													v368 = any(&v367);
													if v368 {
														v370 = v326.wrapping_add(1u32);
														(v325, v326, v327) = (v367, v370, v366);
														continue 'l47;
													} else {
														v330 = v366;
														break 'b59;
													}
												} else {
													v330 = v327;
													break 'b59;
												}
											} else {
												v330 = v327;
												break 'b59;
											}
										}
										'b73: {
											if v279 {
												(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v278, 0u32, v131, v94, v95, v96, v97, v98, v99, v100, v136, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v308, v311, v314, v317, v320);
												'l72: loop {
													'b84: {
														v392 = ceq_r(a3, splat(2u32 as u32));
														v393 = and_r(v373, v392);
														v394 = bic_r(v373, v392);
														v395 = any(&v393);
														if v395 {
															v419 = lda_u64(add64(a1, splat64(16u64 as u64)), v393);
															v424 = lda_u8(add64(v419, cat_w(add_r(add_r(v45, splat(24u32 as u32)), splat(v374 as u32)), R([vdupq_n_u32(0); 2]))), v393);
															v425 = v424;
															v428 = v425;
															break 'b84;
														} else {
															v428 = splat(v35 as u32);
															break 'b84;
														}
													}
													'b93: {
														v429 = bsl_r(v394, splat(v374 as u32), v428);
														v430 = lda_u32(v46, v373);
														v431 = cge_r(v429, v430);
														v436 = orr_r(v431, ne64(and_r(shrv64(v135, and_r(lo::<2, 4>(cat_w(v429, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v437 = v436;
														v438 = bic_r(v373, v437);
														v439 = any(&v438);
														if v439 {
															v441 = i3d784a9d3f163ac6(cx, fp.wrapping_add(22016), v438[0], v438[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v429[0], v429[1]);
															v443 = bsl_r(v438, ceq_r(v441, R([vdupq_n_u32(0); 2])), v436);
															v446 = v443;
															break 'b93;
														} else {
															v446 = v436;
															break 'b93;
														}
													}
													'b101: {
														v447 = v446;
														v448 = and_r(v373, v447);
														v449 = bic_r(v373, v448);
														v450 = bic_r(v449, v375);
														v451 = any(&v450);
														if v451 {
															'b103: {
																v453 = v330;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = ie28a158fb11eab10(cx, fp.wrapping_add(22016), v454[0], v454[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v429[0], v429[1], v135[0], v135[1], v135[2], v135[3]);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 2])), v330);
																	v482 = v479;
																	break 'b103;
																} else {
																	v482 = v330;
																	break 'b103;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v375);
															v488 = any(&v487);
															if v488 {
																v490 = fla((fp as u64).wrapping_add(17664), 48);
																ic5883e199a9607a6(cx, fp.wrapping_add(36864), v487[0], v487[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v429[0], v429[1], v135[0], v135[1], v135[2], v135[3], v490[0], v490[1], v490[2], v490[3]);
																v493 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v495 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v497 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v499 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v503 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v505 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v506 = bsl_w(v487, v493, v376);
																v507 = bsl_w(v487, v495, v377);
																v508 = bsl_w(v487, v497, v378);
																v509 = bsl_w(v487, v499, v379);
																v510 = bsl_w(v487, v501, v380);
																v511 = bsl_r(v487, v503, v381);
																v512 = bsl_r(v487, v505, v382);
																v514 = ceq_r(v512, splat(0u32 as u32));
																v515 = and_r(v487, v514);
																v516 = bsl_r(v515, splat(if false { u32::MAX } else { 0 }), v383);
																v517 = orr_r(v375, v515);
																v518 = bic_r(v487, v485);
																v519 = bic_r(v518, v517);
																v520 = any(&v519);
																if v520 {
																	'b118: {
																		v523 = fla((fp as u64).wrapping_add(20736), 4);
																		v524 = i5750f2fda983e0a6(cx, fp.wrapping_add(22016), v519[0], v519[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v429[0], v429[1], v135[0], v135[1], v135[2], v135[3], v523[0], v523[1], v523[2], v523[3]);
																		v525 = cne_r(v524, splat(0u32 as u32));
																		v526 = and_r(v525, splat(1));
																		v528 = ceq_r(v384, splat(4294967295u32 as u32));
																		v529 = bic_r(v519, v528);
																		v530 = any(&v529);
																		if v530 {
																			'b121: {
																				v534 = cne_r(a3, splat(1u32 as u32));
																				v535 = bic_r(v529, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b126: {
																						v546 = and_r(v525, ceq_r(v385, R([vdupq_n_u32(0); 2])));
																						v547 = v546;
																						v548 = bic_r(v535, v547);
																						v549 = any(&v548);
																						if v549 {
																							'b127: {
																								v556 = ceq_r(v526, and_r(v385, splat(1)));
																								v557 = v556;
																								v558 = and_r(v548, v557);
																								v559 = any(&v558);
																								if v559 {
																									v566 = fla((fp as u64).wrapping_add(22016), 48);
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v558, 48);
																									v568 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v569 = { let c0: R<4> = splat64(65536u64 as u64); i361fa68a319969e2(cx, fp.wrapping_add(24064), v558[0], v558[1], v568[0], v568[1], v568[2], v568[3], c0[0], c0[1], c0[2], c0[3]) };
																									v570 = fla((fp as u64).wrapping_add(22024), 48);
																									v571 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v572 = add64(v569, v571);
																									v574 = lt64(v572, v569);
																									v575 = bic_r(v558, v574);
																									v576 = bsl_w(v575, v572, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v558, 48);
																									v578 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v579 = { let c0: R<4> = splat64(65536u64 as u64); i361fa68a319969e2(cx, fp.wrapping_add(24064), v558[0], v558[1], v578[0], v578[1], v578[2], v578[3], c0[0], c0[1], c0[2], c0[3]) };
																									v580 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v581 = add64(v579, v580);
																									v583 = lt64(v581, v579);
																									v584 = bic_r(v558, v583);
																									v587 = bsl_r(v558, lt64(v576, bsl_w(v584, v581, splat64(18446744073709551615u64 as u64))), v556);
																									v590 = v587;
																									break 'b127;
																								} else {
																									v590 = v556;
																									break 'b127;
																								}
																							}
																							v591 = bsl_r(v548, v590, v546);
																							v562 = v591;
																							break 'b126;
																						} else {
																							v562 = v546;
																							break 'b126;
																						}
																					}
																					v564 = bsl_r(v535, and_r(v562, splat(1)), splat((0i64 as i32) as u32));
																					v552 = v564;
																					break 'b121;
																				} else {
																					v552 = splat((0i64 as i32) as u32);
																					break 'b121;
																				}
																			}
																			v553 = bsl_r(v529, v552, splat((1i64 as i32) as u32));
																			v539 = v553;
																			break 'b118;
																		} else {
																			v539 = splat((1i64 as i32) as u32);
																			break 'b118;
																		}
																	}
																	v541 = cne_r(v539, R([vdupq_n_u32(0); 2]));
																	v542 = and_r(v519, v541);
																	v543 = any(&v542);
																	if v543 {
																		v593 = bsl_r(v542, v429, v384);
																		stj_u64(v542, v506, |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v542, v507, |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v596 = bsl_w(v542, v507, v386);
																		stj_u64(v542, v508, |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v598 = bsl_w(v542, v508, v387);
																		stj_u64(v542, v509, |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v600 = bsl_w(v542, v509, v388);
																		stj_u64(v542, v510, |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v602 = bsl_w(v542, v510, v389);
																		stj_u32(v542, v511, |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v604 = bsl_r(v542, v511, v390);
																		stj_u32(v542, v512, |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v606 = bsl_r(v542, v525, v385);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v593, v606, v596, v598, v600, v602, v604);
																		break 'b101;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																		break 'b101;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																	break 'b101;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
																break 'b101;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
															break 'b101;
														}
													}
													v474 = bic_r(v373, v458);
													v475 = any(&v474);
													if v475 {
														v609 = v374.wrapping_add(1u32);
														if v475 {
															if ((v609 < 64u32)) {
																(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v474, v609, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l72;
															} else {
																(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b73;
															}
														} else {
															(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b73;
														}
													} else {
														(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b73;
													}
												}
											} else {
												(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v131, splat(4294967295u32 as u32), v136, splat(if false { u32::MAX } else { 0 }), v308, v320, v314, v311, v317, v94, v95, v96, v97, v98, v99, v100);
												break 'b73;
											}
										}
										v413 = bic_r(v278, v397);
										v414 = any(&v413);
										if v414 {
											v618 = ceq_r(v398, splat(4294967295u32 as u32));
											v619 = and_r(v413, v618);
											v620 = bsl_r(v619, splat(if false { u32::MAX } else { 0 }), v399);
											v621 = orr_r(v397, v619);
											v622 = bic_r(v413, v276);
											v623 = bic_r(v622, v621);
											v624 = any(&v623);
											if v624 {
												'b94: {
													v628 = ceq_r(v400, R([vdupq_n_u32(0); 2]));
													v629 = and_r(v623, v628);
													v631 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
													v632 = ib75bd64a34c586c6(cx, fp.wrapping_add(22016), v623[0], v623[1], v304[0], v304[1], v304[2], v304[3], v137[0], v137[1], v137[2], v137[3], v138[0], v138[1], v138[2], v138[3]);
													v633 = bsl_w(v623, v632, v137);
													v634 = ge64(splat64(4294967295u64 as u64), v138);
													v637 = and_r(v634, ge64(splat64(4294967295u64 as u64), v401));
													v638 = and_r(v623, v637);
													v640 = shr64(mul64(v138, v401), (16u64 as u32) % 64);
													v641 = bic_r(v623, v276);
													v642 = bic_r(v641, v638);
													v643 = any(&v642);
													if v643 {
														v647 = ge64(v138, v401);
														v648 = bic_r(v642, v647);
														v649 = bsl_w(v648, v401, v138);
														v650 = bsl_w(v648, v138, v401);
														v652 = { let c0: R<4> = shr64(v649, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(23552), v642[0], v642[1], c0[0], c0[1], c0[2], c0[3], v650[0], v650[1], v650[2], v650[3]) };
														v653 = bsl_w(v642, v652, v640);
														v656 = v653;
														break 'b94;
													} else {
														v656 = v640;
														break 'b94;
													}
												}
												'b102: {
													v657 = bsl_w(v623, v656, v138);
													if a7 {
														v662 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), v398), R([vdupq_n_u32(0); 2])));
														sta_u8(v662, v623, and_r(v402, splat(0xff)));
														v665 = add_r(v45, splat(152u32 as u32));
														v669 = add64(a6, cat_w(add_r(v665, mul_r(splat(4u32 as u32), v398)), R([vdupq_n_u32(0); 2])));
														v671 = lt64(splat64(4294967295u64 as u64), v403);
														v672 = bic_r(v623, v671);
														sta_u32(v669, v623, bsl_r(v672, (lo::<2, 4>(v403)), splat(4294967295u32 as u32)));
														v679 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v102), R([vdupq_n_u32(0); 2])));
														sta_u8(v679, v623, and_r(v398, splat(0xff)));
														break 'b102;
													} else {
														break 'b102;
													}
												}
												v685 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v398, R([vdupq_n_u32(0); 2]))), splat(63)));
												v687 = bsl_w(v623, orr_r(v103, v685), v103);
												v689 = bsl_w(v623, orr_r(v135, v685), v135);
												v691 = bsl_r(v623, add_r(v102, splat(1u32 as u32)), v102);
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v689, v404, v405, v620, v633, v657, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v631, v691, v687);
												break 'b41;
											} else {
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v135, v404, v405, v620, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
												break 'b41;
											}
										} else {
											(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v397, v135, v404, v405, v399, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
											break 'b41;
										}
									}
								} else {
									(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
									break 'b41;
								}
							} else {
								(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
								break 'b41;
							}
						}
						v302 = bic_r(v111, v282);
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v302, v283, v282, v284, v285, v139, v140, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v106 = bic_r(v7, v83);
			v107 = any(&v106);
			if v107 {
				'b29: {
					if a7 {
						'b35: {
							if v107 {
								(v704, v705) = (0u32, v102);
								'l34: loop {
									'b48: {
										v706 = (v704 as u64);
										v710 = eq64(and_r(shr64(v103, (v706 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v711 = and_r(v106, v710);
										v712 = any(&v711);
										if v712 {
											v725 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v705), R([vdupq_n_u32(0); 2])));
											sta_u8(v725, v711, splat(((v704 as u8)) as u32));
											v729 = bsl_r(v711, add_r(v705, splat(1u32 as u32)), v705);
											v732 = v729;
											break 'b48;
										} else {
											v732 = v705;
											break 'b48;
										}
									}
									if v107 {
										v734 = v704.wrapping_add(1u32);
										if v107 {
											if ((v734 < 64u32)) {
												(v704, v705) = (v734, v732);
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
						v716 = add64(a6, cat_w(add_r(v45, splat(1704u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u64_o(v716, v106, shr64(v90, (16u64 as u32) % 64));
						break 'b29;
					} else {
						break 'b29;
					}
				}
				{ let v: R<4> = v89; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v102; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v702 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v88);
				v695 = v702;
				break 'b23;
			} else {
				v695 = v88;
				break 'b23;
			}
		}
		return v695;
	}
}

/// `runs_same`, called.
pub(super) unsafe extern "C" fn ida4a77474404053b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = i7a48aae16f2fc846(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a1[0], a1[1], v16);
				v20 = i1f8f171825f4db07(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a2, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `merge_enc_inner`, called.
pub(super) unsafe extern "C" fn idaa1cea98ea82d78(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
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
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v6[0], v6[1], v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v6[0], v6[1], a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v6[0], v6[1], v56);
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
				i767a4e028e321af8(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i7489e3539928ab5c(cx, fp.wrapping_add(56832), v99[0], v99[1], v111, v108[0], v108[1], v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				{ let c0: R<4> = splat64(v120 as u64); if90de104be2fec94(cx, fp.wrapping_add(56832), v99[0], v99[1], c0[0], c0[1], c0[2], c0[3], v102[0], v102[1], v102[2], v102[3], v126[0], v126[1], v127.wrapping_sub(v128)) };
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				{ let c0: R<4> = splat64(v117 as u64); id3055f5aec733f41(cx, fp.wrapping_add(56832), v99[0], v99[1], v102[0], v102[1], v102[2], v102[3], v121[0], v121[1], v121[2], v121[3], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v133.wrapping_sub(v134)) };
				i34215ebe4aaf6d13(cx, fp.wrapping_add(56832), v99[0], v99[1], v132[0], v132[1], v132[2], v132[3], v90[0], v90[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

