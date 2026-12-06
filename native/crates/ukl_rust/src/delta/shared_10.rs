//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `seq_b`, called.
pub(super) unsafe extern "C" fn i23b257954309ade4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v39; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v51; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(64u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `ch_key_step`, called.
pub(super) unsafe extern "C" fn i23b9820e7bf0742c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: bool;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = id96e09d8698b32c8(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				'b7: {
					v25 = (v19 < a3);
					if v25 {
						v29 = bsl_r(v18, cne_r(v20, splat(4294967295u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						v32 = v29;
						break 'b7;
					} else {
						v32 = splat(if v25 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v33 = v32;
				v34 = and_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v37 = { let c0: R<2> = splat(v15 as u32); i3208a6120f978add(cx, fp.wrapping_add(26112), v34[0], v34[1], a0, c0[0], c0[1], v20[0], v20[1]) };
					v38 = fla((fp as u64).wrapping_add(22784), 80);
					i071bde0aa29679b7(cx, fp.wrapping_add(26112), v34[0], v34[1], a0, v37[0], v37[1]);
					v40 = fla((fp as u64).wrapping_add(34816), 80);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v34, 80);
					v42 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(26112), v34[0], v34[1], v38[0], v38[1], v38[2], v38[3], v20[0], v20[1], c0[0], c0[1]) };
					v43 = { let c0: R<2> = splat(v15 as u32); i3208a6120f978add(cx, fp.wrapping_add(26112), v34[0], v34[1], a0, c0[0], c0[1], v20[0], v20[1]) };
					i071bde0aa29679b7(cx, fp.wrapping_add(26112), v34[0], v34[1], a0, v43[0], v43[1]);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v34, 80);
					v46 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(26112), v34[0], v34[1], v38[0], v38[1], v38[2], v38[3], v20[0], v20[1], c0[0], c0[1]) };
					v47 = i3249a18d04a35d3c(cx, fp.wrapping_add(8704), v34[0], v34[1], a0, a1, a2, false, v42[0], v42[1], v42[2], v42[3], v46[0], v46[1], v46[2], v46[3]);
					v48 = bsl_r(v34, v47, v20);
					if v35 {
						v51 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v34, v51, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `wave_seed_seed_items`'s chunk of every lane.
pub(super) unsafe fn i240ec7b8045ff86d(cx: Cx) {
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
	i4f422c4a763cafee(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i242b3f0c69636c2a(cx: Cx) {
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
	ia60afca2869f5ace(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_tape_end`, called.
pub(super) unsafe extern "C" fn i242c9208b33bbbad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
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
					v41 = i370d98029b17c00d(cx, fp.wrapping_add(1536), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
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
				v49 = i1331fbc34ef9b77a(cx, fp.wrapping_add(1536), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i9ae3e67238250ad7(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, v20, a3[0], a3[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_bound`, called.
pub(super) unsafe extern "C" fn i24604802a22a4217(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v76: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: bool;
	let mut v71: u32;
	let mut v72: u64;
	let mut v80: R<2>;
	let mut v84: bool;
	let mut v81: bool;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v96: bool;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: bool;
	let mut v113: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v117: u32;
	let mut v124: u64;
	let mut v125: i64;
	let mut v136: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v142: bool;
	let mut v211: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v220: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v223: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v228: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v176: i64;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v235: bool;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: u64;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v237: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v273: R<2>;
	let mut v286: bool;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v334: u64;
	let mut v336: u64;
	let mut v337: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v309: bool;
	let mut v345: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v347: R<2>;
	let mut v348: u32;
	let mut v349: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v350: bool;
	let mut v354: bool;
	let mut v352: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: u32;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v366: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v453: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v463: R<2>;
	let mut v373: u32;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v467: R<4>;
	let mut v468: i64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v465: bool;
	let mut v382: bool;
	let mut v486: u32;
	let mut v482: u64;
	let mut v484: u32;
	let mut v391: u32;
	let mut v392: bool;
	let mut v384: R<2>;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v490: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v491: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v425: u32;
	let mut v427: u32;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v501: bool;
	let mut v493: R<2>;
	let mut v403: u64;
	let mut v407: u16;
	let mut v408: u32;
	let mut v410: u64;
	let mut v417: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v420: u32;
	let mut v434: u32;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v513: u64;
	let mut v515: u32;
	let mut v516: bool;
	let mut v520: u32;
	let mut v521: u32;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: u32;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v538: u32;
	let mut v539: bool;
	let mut v531: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v572: R<2>;
	let mut v550: u64;
	let mut v554: u16;
	let mut v555: u32;
	let mut v557: u64;
	let mut v564: R<2>;
	let mut v585: u32;
	let mut v580: R<4>;
	let mut v567: u32;
	let mut v574: R<4>;
	let mut v575: u32;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v600: u32;
	let mut v576: i64;
	let mut v578: R<4>;
	let mut v591: u32;
	let mut v594: u32;
	'b4: {
		v11 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v42 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 4294967295u32)) {
			(v45, v46) = (v42, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v47 = (fp as u64).wrapping_add(768);
					v48 = (fp as u64).wrapping_add(3328);
					idc4517e04793b4dc(cx, fp.wrapping_add(9728), v11[0], v11[1], a0, v45);
					v50 = (fp as u64).wrapping_add(18432);
					core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 80);
					core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 80);
					v54 = (((v48.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v56 = (((v48.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v58 = (((v48.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v60 = (((v48.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v62 = (((v48.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v64 = (((v48.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v66 = (((v48.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v68 = (((v48.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v70 = ((((v48.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
					v71 = v64.wrapping_sub(v62);
					v72 = a0.wrapping_add(184u64);
					core::ptr::copy((v47 as u64) as *const u8, (v72 as u64) as *mut u8, 80);
					if ((v71 == 0u32)) {
						v80 = v46;
						break 'b7;
					} else {
						v84 = any(&v11);
						if v84 {
							'b18: {
								if v70 {
									'b19: {
										v88 = a0.wrapping_add(304u64);
										v89 = (((v88 as u64)) as *const u32).read_unaligned();
										if ((v89 != 0u32)) {
											v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v107 = (((v54.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v99.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
											v110 = v107;
											break 'b19;
										} else {
											v110 = 0u64;
											break 'b19;
										}
									}
									if ((v110 == 0u64)) {
										v113 = add_r(v46, splat(v71 as u32));
										v80 = v113;
										break 'b7;
									} else {
										if v84 {
											v117 = (((v54.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
											v124 = v110.wrapping_add(4u64.wrapping_mul((((v117 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											v125 = i68eff0fcd8f8512d(cx, fp.wrapping_add(9728), v11[0], v11[1], a0, 0u32);
											v136 = (((v54.wrapping_add(((v110.wrapping_add(((4u32.wrapping_mul(((((((((v125 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v117))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
											(v139, v140, v141) = (v11, splat(v136 as u32), v46);
											'l29: loop {
												v142 = any(&v139);
												if v142 {
													v145 = cne_r(v140, splat(0u32 as u32));
													v146 = and_r(v139, v145);
													v147 = any(&v146);
													if v147 {
														'b46: {
															v151 = sub_r(add_r(splat(v62 as u32), v140), splat(1u32 as u32));
															v152 = (((v88 as u64)) as *const u32).read_unaligned();
															v153 = { let c0: R<2> = splat(v152 as u32); iaee41baef7f05f6e(cx, fp.wrapping_add(9728), v146[0], v146[1], a0, v47, v151[0], v151[1], c0[0], c0[1]) };
															v154 = ceq_r(v153, splat((0i64 as i32) as u32));
															v155 = v154;
															v156 = and_r(v146, v155);
															v157 = any(&v156);
															if v157 {
																'b49: {
																	v160 = (fp as u64).wrapping_add(9984);
																	core::ptr::copy((v47 as u64) as *const u8, (v160 as u64) as *mut u8, 80);
																	v162 = a0.wrapping_add(352u64);
																	v163 = (((v162 as u64)) as *const u32).read_unaligned();
																	v164 = (v163 != 4294967295u32);
																	if v164 {
																		v173 = (((v162 as u64)) as *const u32).read_unaligned();
																		v174 = { let c0: R<2> = splat(v173 as u32); i09db7303a98d369a(cx, fp.wrapping_add(13312), v156[0], v156[1], v160, v151[0], v151[1], c0[0], c0[1]) };
																		v176 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																		v178 = bsl_r(v156, ge64s(v174, splat64(v176 as u64)), splat(if v164 { u32::MAX } else { 0 }));
																		v181 = v178;
																		break 'b49;
																	} else {
																		v181 = splat(if v164 { u32::MAX } else { 0 });
																		break 'b49;
																	}
																}
																v183 = bsl_r(v156, ceq_r(v181, R([vdupq_n_u32(0); 2])), v154);
																v167 = v183;
																break 'b46;
															} else {
																v167 = v154;
																break 'b46;
															}
														}
														v168 = v167;
														v169 = and_r(v146, v168);
														v171 = bsl_r(v169, add_r(v141, splat(1u32 as u32)), v141);
														if v147 {
															v186 = mul_r(splat(4u32 as u32), sub_r(v140, splat(1u32 as u32)));
															v191 = ld_u32((0u64.wrapping_add((v124 as u64)).wrapping_add((v54 as u64))) as *const u8, ix_on(v146, v186), 1);
															(v139, v140, v141) = (v146, v191, v171);
															continue 'l29;
														} else {
															(v93, v94, v95) = (v15, v11, v171);
															break 'b18;
														}
													} else {
														(v93, v94, v95) = (v15, v11, v141);
														break 'b18;
													}
												} else {
													(v93, v94, v95) = (v15, v11, v141);
													break 'b18;
												}
											}
										} else {
											(v93, v94, v95) = (v11, v15, v46);
											break 'b18;
										}
									}
								} else {
									(v93, v94, v95) = (v11, v15, v46);
									break 'b18;
								}
							}
							v96 = any(&v93);
							if v96 {
								'b28: {
									v194 = a0.wrapping_add(304u64);
									v195 = (((v194 as u64)) as *const u32).read_unaligned();
									v196 = (v195 != 0u32);
									if v196 {
										v199 = ie15d13aeab85cb41(cx, fp.wrapping_add(9728), v93[0], v93[1], a0, v45);
										v201 = bsl_r(v93, ceq_r(v199, R([vdupq_n_u32(0); 2])), splat(if v196 { u32::MAX } else { 0 }));
										v204 = v201;
										break 'b28;
									} else {
										v204 = splat(if v196 { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v205 = v204;
								v206 = and_r(v93, v205);
								v207 = orr_r(v94, v206);
								v208 = bic_r(v93, v207);
								v209 = any(&v208);
								if v209 {
									v211 = ie0146f2cf163d0dd(cx, fp.wrapping_add(9728), v208[0], v208[1], a0, v47);
									if v211 {
										v215 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v217 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v220 = bsl_r(v208, add_r(v95, splat(v215.wrapping_sub(v217) as u32)), v95);
										v80 = v220;
										break 'b7;
									} else {
										if v209 {
											v223 = (((v194 as u64)) as *const u32).read_unaligned();
											if ((v223 == 0u32)) {
												v228 = bsl_r(v208, add_r(v95, splat(v71 as u32)), v95);
												v80 = v228;
												break 'b7;
											} else {
												if v209 {
													(v233, v234) = (v208, splat(0u32 as u32));
													'l52: loop {
														'b57: {
															v235 = any(&v233);
															if v235 {
																'b58: {
																	v243 = (((v194 as u64)) as *const u32).read_unaligned();
																	v244 = clt_r(v234, splat(v243 as u32));
																	v246 = and_r(v244, clt_r(v234, splat(v68 as u32)));
																	v247 = v246;
																	v248 = and_r(v233, v247);
																	v249 = any(&v248);
																	if v249 {
																		v254 = ld_u8((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v248, v234), 1);
																		v255 = v254;
																		v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v264 = bsl_r(v248, ceq_r(v255, and_r((lo::<2, 4>(shrv64(splat64(v257 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v234), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v246);
																		v267 = v264;
																		break 'b58;
																	} else {
																		v267 = v246;
																		break 'b58;
																	}
																}
																v268 = v267;
																v269 = and_r(v233, v268);
																v270 = any(&v269);
																if v270 {
																	v273 = bsl_r(v269, add_r(v234, splat(1u32 as u32)), v234);
																	(v233, v234) = (v269, v273);
																	continue 'l52;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														}
														'b64: {
															v237 = (((v194 as u64)) as *const u32).read_unaligned();
															v239 = ceq_r(v234, splat(v237 as u32));
															v240 = and_r(v208, v239);
															v241 = any(&v240);
															if v241 {
																(v283, v284, v285) = (v240, splat(v62 as u32), splat(v64 as u32));
																'l63: loop {
																	'b71: {
																		v286 = any(&v283);
																		if v286 {
																			v289 = clt_r(v284, v285);
																			v290 = and_r(v283, v289);
																			v291 = any(&v290);
																			if v291 {
																				v295 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v284, v285).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																				v296 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v47 as u64); i2aaaee57badfc4dc(cx, fp.wrapping_add(9728), v290[0], v290[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v295[0], v295[1], v234[0], v234[1]) };
																				v298 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v296.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																				v299 = and_r(v290, v298);
																				v300 = bic_r(v290, v298);
																				v302 = bsl_r(v299, add_r(v295, splat(1u32 as u32)), v284);
																				v303 = bsl_r(v300, v295, v285);
																				(v283, v284, v285) = (v290, v302, v303);
																				continue 'l63;
																			} else {
																				(v306, v307, v308) = (v240, v284, splat(v64 as u32));
																				break 'b71;
																			}
																		} else {
																			(v306, v307, v308) = (v240, v284, splat(v64 as u32));
																			break 'b71;
																		}
																	}
																	'l71: loop {
																		'b79: {
																			v309 = any(&v306);
																			if v309 {
																				v317 = clt_r(v307, v308);
																				v318 = and_r(v306, v317);
																				v319 = any(&v318);
																				if v319 {
																					v323 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v307, v308).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																					v324 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v47 as u64); i2aaaee57badfc4dc(cx, fp.wrapping_add(9728), v318[0], v318[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v323[0], v323[1], v234[0], v234[1]) };
																					v326 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v324.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																					v327 = and_r(v318, v326);
																					v328 = bic_r(v318, v326);
																					v330 = bsl_r(v327, add_r(v323, splat(1u32 as u32)), v307);
																					v331 = bsl_r(v328, v323, v308);
																					(v306, v307, v308) = (v318, v330, v331);
																					continue 'l71;
																				} else {
																					break 'b79;
																				}
																			} else {
																				break 'b79;
																			}
																		}
																		v313 = bsl_r(v240, add_r(v95, sub_r(v307, v284)), v95);
																		v314 = orr_r(v207, v240);
																		(v278, v279) = (v314, v313);
																		break 'b64;
																	}
																}
															} else {
																(v278, v279) = (v207, v95);
																break 'b64;
															}
														}
														v280 = bic_r(v208, v278);
														v281 = any(&v280);
														if v281 {
															'b76: {
																v334 = (fp as u64).wrapping_add(9728);
																core::ptr::copy((v47 as u64) as *const u8, (v334 as u64) as *mut u8, 80);
																v336 = (fp as u64).wrapping_add(9792);
																v337 = ((((v336 as u64)) as *const u8).read_unaligned() != 0);
																if v337 {
																	v345 = 0u32;
																	break 'b76;
																} else {
																	v341 = (((v334 as u64)) as *const u64).read_unaligned();
																	v343 = (((v341.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v345 = v343;
																	break 'b76;
																}
															}
															(v347, v348, v349) = (v280, 0u32, splat(4294967295u32 as u32));
															'l80: loop {
																'b85: {
																	v350 = any(&v347);
																	if v350 {
																		'b86: {
																			v354 = (v348 < v345);
																			if v354 {
																				v358 = bsl_r(v347, ceq_r(v349, splat(4294967295u32 as u32)), splat(if v354 { u32::MAX } else { 0 }));
																				v361 = v358;
																				break 'b86;
																			} else {
																				v361 = splat(if v354 { u32::MAX } else { 0 });
																				break 'b86;
																			}
																		}
																		v362 = v361;
																		v363 = and_r(v347, v362);
																		v364 = any(&v363);
																		if v364 {
																			'b98: {
																				v366 = i55f2b49d0a64fd3f(cx, fp.wrapping_add(9728), v363[0], v363[1], v47, v348);
																				v368 = (((v366.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																				v369 = (v368 == 2u32);
																				if v369 {
																					v373 = (((v366.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																					v374 = (((v194 as u64)) as *const u32).read_unaligned();
																					v376 = bsl_r(v363, splat(if ((v373 >= v374)) { u32::MAX } else { 0 }), splat(if v369 { u32::MAX } else { 0 }));
																					(v379, v380, v381) = (v363, 0u32, v376);
																					break 'b98;
																				} else {
																					(v379, v380, v381) = (v363, 0u32, splat(if v369 { u32::MAX } else { 0 }));
																					break 'b98;
																				}
																			}
																			'l98: loop {
																				'b106: {
																					v382 = any(&v379);
																					if v382 {
																						'b108: {
																							v391 = (((v194 as u64)) as *const u32).read_unaligned();
																							v392 = (v380 < v391);
																							if v392 {
																								v395 = bsl_r(v379, v381, splat(if v392 { u32::MAX } else { 0 }));
																								v398 = v395;
																								break 'b108;
																							} else {
																								v398 = splat(if v392 { u32::MAX } else { 0 });
																								break 'b108;
																							}
																						}
																						v399 = v398;
																						v400 = and_r(v379, v399);
																						v401 = any(&v400);
																						if v401 {
																							v403 = v366.wrapping_add(8u64);
																							v407 = (((v403.wrapping_add(((2u32.wrapping_mul(v380) as u64))) as u64)) as *const u16).read_unaligned();
																							v408 = (v407 as u32);
																							v410 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																							v417 = bsl_r(v400, splat(if ((v408 == ((((v410.wrapping_shr(((4u32.wrapping_mul(v380) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v381);
																							if v401 {
																								v420 = v380.wrapping_add(1u32);
																								(v379, v380, v381) = (v400, v420, v417);
																								continue 'l98;
																							} else {
																								v384 = v417;
																								break 'b106;
																							}
																						} else {
																							v384 = v381;
																							break 'b106;
																						}
																					} else {
																						v384 = v381;
																						break 'b106;
																					}
																				}
																				'b115: {
																					v386 = ceq_r(v384, R([vdupq_n_u32(0); 2]));
																					v387 = and_r(v363, v386);
																					v388 = bic_r(v363, v387);
																					v389 = any(&v388);
																					if v389 {
																						ife783d2ad42206e7(cx, fp.wrapping_add(9728), v388[0], v388[1], a0, v366);
																						v425 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																						v427 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																						v429 = bsl_r(v388, splat(v425.wrapping_sub(v427) as u32), v349);
																						v432 = v429;
																						break 'b115;
																					} else {
																						v432 = v349;
																						break 'b115;
																					}
																				}
																				if v364 {
																					v434 = v348.wrapping_add(1u32);
																					(v347, v348, v349) = (v363, v434, v432);
																					continue 'l80;
																				} else {
																					v352 = v432;
																					break 'b85;
																				}
																			}
																		} else {
																			v352 = v349;
																			break 'b85;
																		}
																	} else {
																		v352 = v349;
																		break 'b85;
																	}
																}
																if v281 {
																	'b97: {
																		v437 = ceq_r(v352, splat(4294967295u32 as u32));
																		v438 = v437;
																		v439 = and_r(v280, v438);
																		v440 = (((base_on(&v439, (v194 as u64)) as u64)) as *const u32).read_unaligned();
																		v442 = and_r(v437, splat(if ((v440 == 1u32)) { u32::MAX } else { 0 }));
																		v444 = and_r(v442, splat(if ((v58 != 0u64)) { u32::MAX } else { 0 }));
																		v447 = and_r(v444, splat(if ((v60 != 2u32)) { u32::MAX } else { 0 }));
																		v448 = and_r(v280, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v457 = i1cee01c26f5b80c7(cx, fp.wrapping_add(9728), v448[0], v448[1], v58, ((((v453.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			v459 = (((v457 as u64)) as u64);
																			if ((v459 != 0u64)) {
																				v467 = fla((fp as u64).wrapping_add(8192), 8);
																				v468 = i68eff0fcd8f8512d(cx, fp.wrapping_add(9728), v448[0], v448[1], a0, 0u32);
																				v469 = (fp as u64).wrapping_add(8448);
																				ib161686977237e02(cx, fp.wrapping_add(9728), v448[0], v448[1], v459, v468);
																				v471 = (fp as u64).wrapping_add(11264);
																				core::ptr::copy((v471 as u64) as *const u8, (v469 as u64) as *mut u8, 8);
																				cpy(at((fp as u64).wrapping_add(8192), iota(0), 8), [(v469 as u64); 8], &v448, 8);
																				v474 = fla((fp as u64).wrapping_add(8196), 8);
																				v475 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 8);
																				v476 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 8);
																				v478 = bsl_r(v448, sub_r(v475, v476), v352);
																				v463 = v478;
																				break 'b97;
																			} else {
																				v463 = v352;
																				break 'b97;
																			}
																		} else {
																			v463 = v352;
																			break 'b97;
																		}
																	}
																	'b103: {
																		core::ptr::copy((v47 as u64) as *const u8, (v334 as u64) as *mut u8, 80);
																		v465 = ((((v336 as u64)) as *const u8).read_unaligned() != 0);
																		if v465 {
																			v486 = 0u32;
																			break 'b103;
																		} else {
																			v482 = (((v334 as u64)) as *const u64).read_unaligned();
																			v484 = (((v482.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																			v486 = v484;
																			break 'b103;
																		}
																	}
																	(v488, v489, v490) = (v280, 0u32, v463);
																	'l107: loop {
																		'b118: {
																			v491 = any(&v488);
																			if v491 {
																				'b123: {
																					v501 = (v489 < v486);
																					if v501 {
																						v505 = bsl_r(v488, ceq_r(v490, splat(4294967295u32 as u32)), splat(if v501 { u32::MAX } else { 0 }));
																						v508 = v505;
																						break 'b123;
																					} else {
																						v508 = splat(if v501 { u32::MAX } else { 0 });
																						break 'b123;
																					}
																				}
																				v509 = v508;
																				v510 = and_r(v488, v509);
																				v511 = any(&v510);
																				if v511 {
																					'b128: {
																						v513 = i55f2b49d0a64fd3f(cx, fp.wrapping_add(9728), v510[0], v510[1], v47, v489);
																						v515 = (((v513.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																						v516 = (v515 == 0u32);
																						if v516 {
																							v520 = (((v513.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																							v521 = (((v194 as u64)) as *const u32).read_unaligned();
																							v523 = bsl_r(v510, splat(if ((v520 == v521)) { u32::MAX } else { 0 }), splat(if v516 { u32::MAX } else { 0 }));
																							(v526, v527, v528) = (v510, 0u32, v523);
																							break 'b128;
																						} else {
																							(v526, v527, v528) = (v510, 0u32, splat(if v516 { u32::MAX } else { 0 }));
																							break 'b128;
																						}
																					}
																					'l128: loop {
																						'b133: {
																							v529 = any(&v526);
																							if v529 {
																								'b134: {
																									v538 = (((v194 as u64)) as *const u32).read_unaligned();
																									v539 = (v527 < v538);
																									if v539 {
																										v542 = bsl_r(v526, v528, splat(if v539 { u32::MAX } else { 0 }));
																										v545 = v542;
																										break 'b134;
																									} else {
																										v545 = splat(if v539 { u32::MAX } else { 0 });
																										break 'b134;
																									}
																								}
																								v546 = v545;
																								v547 = and_r(v526, v546);
																								v548 = any(&v547);
																								if v548 {
																									v550 = v513.wrapping_add(8u64);
																									v554 = (((v550.wrapping_add(((2u32.wrapping_mul(v527) as u64))) as u64)) as *const u16).read_unaligned();
																									v555 = (v554 as u32);
																									v557 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																									v564 = bsl_r(v547, splat(if ((v555 == ((((v557.wrapping_shr(((4u32.wrapping_mul(v527) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v528);
																									if v548 {
																										v567 = v527.wrapping_add(1u32);
																										(v526, v527, v528) = (v547, v567, v564);
																										continue 'l128;
																									} else {
																										v531 = v564;
																										break 'b133;
																									}
																								} else {
																									v531 = v528;
																									break 'b133;
																								}
																							} else {
																								v531 = v528;
																								break 'b133;
																							}
																						}
																						'b141: {
																							v533 = ceq_r(v531, R([vdupq_n_u32(0); 2]));
																							v534 = and_r(v510, v533);
																							v535 = bic_r(v510, v534);
																							v536 = any(&v535);
																							if v536 {
																								'b146: {
																									if v536 {
																										v585 = (((v194 as u64)) as *const u32).read_unaligned();
																										if ((0u32 < v585)) {
																											(v574, v575) = (splat64(2611923443488327891u64 as u64), 0u32);
																											'l149: loop {
																												v576 = i68eff0fcd8f8512d(cx, fp.wrapping_add(9728), v535[0], v535[1], a0, v575);
																												v578 = { let c0: R<4> = splat64(v54 as u64); let c1: R<4> = splat64(((v576 as u64)) as u64); i6a4c51a5461a99c6(cx, fp.wrapping_add(9728), v535[0], v535[1], c0[0], c0[1], c0[2], c0[3], 0u32, v574[0], v574[1], v574[2], v574[3], c1[0], c1[1], c1[2], c1[3]) };
																												if v536 {
																													v591 = v575.wrapping_add(1u32);
																													if v536 {
																														v594 = (((v194 as u64)) as *const u32).read_unaligned();
																														if ((v591 < v594)) {
																															(v574, v575) = (v578, v591);
																															continue 'l149;
																														} else {
																															v580 = v578;
																															break 'b146;
																														}
																													} else {
																														v580 = v578;
																														break 'b146;
																													}
																												} else {
																													v580 = v578;
																													break 'b146;
																												}
																											}
																										} else {
																											v580 = splat64(2611923443488327891u64 as u64);
																											break 'b146;
																										}
																									} else {
																										v580 = splat64(2611923443488327891u64 as u64);
																										break 'b146;
																									}
																								}
																								v581 = { let c0: R<4> = splat64(v54 as u64); i4e12d612fdb87274(cx, fp.wrapping_add(9728), v535[0], v535[1], c0[0], c0[1], c0[2], c0[3], 0u32, v489, v580[0], v580[1], v580[2], v580[3]) };
																								v583 = bsl_r(v535, (lo::<2, 4>(v581)), v490);
																								v572 = v583;
																								break 'b141;
																							} else {
																								v572 = v490;
																								break 'b141;
																							}
																						}
																						if v511 {
																							v600 = v489.wrapping_add(1u32);
																							(v488, v489, v490) = (v510, v600, v572);
																							continue 'l107;
																						} else {
																							v493 = v572;
																							break 'b118;
																						}
																					}
																				} else {
																					v493 = v490;
																					break 'b118;
																				}
																			} else {
																				v493 = v490;
																				break 'b118;
																			}
																		}
																		v495 = ceq_r(v493, splat(4294967295u32 as u32));
																		v496 = bic_r(v280, v495);
																		v499 = bsl_r(v280, add_r(v279, bsl_r(v496, v493, splat(v71 as u32))), v279);
																		v80 = v499;
																		break 'b7;
																	}
																} else {
																	v80 = v279;
																	break 'b7;
																}
															}
														} else {
															v80 = v279;
															break 'b7;
														}
													}
												} else {
													v80 = v95;
													break 'b7;
												}
											}
										} else {
											v80 = v95;
											break 'b7;
										}
									}
								} else {
									v80 = v95;
									break 'b7;
								}
							} else {
								v80 = v95;
								break 'b7;
							}
						} else {
							v80 = v46;
							break 'b7;
						}
					}
				}
				v81 = any(&v11);
				if v81 {
					if ((v66 != 4294967295u32)) {
						(v45, v46) = (v66, v80);
						continue 'l3;
					} else {
						v76 = v80;
						break 'b4;
					}
				} else {
					v76 = v80;
					break 'b4;
				}
			}
		} else {
			v76 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v76;
}

/// `drop_parts_clear_items_n`, called.
pub(super) unsafe extern "C" fn i24c20264b0eafecf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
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
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ie1a04c412fb097b9(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v19);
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

/// `ukl_tg_exclusive_sum_u64`, called.
pub(super) unsafe extern "C" fn i24f5d11ca8cbfe75(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: u64;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = id6871cb91f0bf990(cx, fp.wrapping_add(3584), v3[0], v3[1], v19[0], v19[1], v19[2], v19[3], v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
						(v19, v20) = (v26, v34);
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
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v42, 4, v31, (lo::<2, 4>(v26)));
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v48, 4, v31, (lo::<2, 4>(shr64(v26, (32u64 as u32) % 64))));
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((fp as u64).wrapping_add(3072), 4);
		{ let v: R<4> = v88; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v: R<4> = splat64(v85 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		return ;
	}
}

/// `house_adds`, called.
pub(super) unsafe extern "C" fn i252a48f3347d72ce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v176: R<2>;
	let mut v144: i64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v170: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v211: bool;
	let mut v162: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v273: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v265: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = i02046eb0ff24ad87(cx, fp.wrapping_add(31744), v130[0], v130[1], a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = fla((fp as u64).wrapping_add(38144), 368);
								v188 = (fp as u64).wrapping_add(49920);
								i297acb71bf87cbcb(cx, fp.wrapping_add(73728), v106[0], v106[1], a0, a4);
								v190 = (fp as u64).wrapping_add(91648);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 368);
								cpy(at((fp as u64).wrapping_add(38144), iota(0), 368), [(v188 as u64); 8], &v106, 368);
								v193 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v199 = fla((fp as u64).wrapping_add(61952), 368);
								cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(38144), &v106, 368);
								v201 = fla((fp as u64).wrapping_add(18688), 368);
								cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(61952), &v106, 368);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(18688), &v106, 368);
								v204 = i2df3af30b6086034(cx, fp.wrapping_add(31744), v106[0], v106[1], v179[0], v179[1], v179[2], v179[3]);
								(v207, v208, v209, v210) = (v106, v204, v104, v105);
								'l46: loop {
									'b55: {
										v211 = any(&v207);
										if v211 {
											v219 = cne_r(v208, splat(4294967295u32 as u32));
											v220 = and_r(v207, v219);
											v221 = any(&v220);
											if v221 {
												'b61: {
													if v221 {
														(v226, v227, v228) = (v220, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v229 = v227;
																v230 = and_r(v226, v229);
																v231 = any(&v230);
																if v231 {
																	v244 = i412bd789014d4bdb(cx, fp.wrapping_add(41472), v230[0], v230[1], a0, a4, v208[0], v208[1]);
																	v245 = fla((fp as u64).wrapping_add(38144), 80);
																	i071bde0aa29679b7(cx, fp.wrapping_add(41472), v230[0], v230[1], a0, v244[0], v244[1]);
																	v247 = fla((fp as u64).wrapping_add(50176), 80);
																	cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v230, 80);
																	v249 = { let c0: R<2> = splat(v228 as u32); if127705edc45d57b(cx, fp.wrapping_add(41472), v230[0], v230[1], v245[0], v245[1], v245[2], v245[3], v208[0], v208[1], c0[0], c0[1]) };
																	v250 = 8u32.wrapping_mul(v228);
																	v251 = add_r(v181, splat(v250 as u32));
																	v254 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v230, v251), 1);
																	v257 = bsl_r(v230, eq64(v249, v254), v227);
																	v260 = v257;
																	break 'b66;
																} else {
																	v260 = v227;
																	break 'b66;
																}
															}
															v261 = bsl_r(v226, v260, v227);
															v262 = bic_r(v226, v209);
															v263 = any(&v262);
															if v263 {
																v265 = v228.wrapping_add(1u32);
																if v263 {
																	if ((v265 < 4u32)) {
																		(v226, v227, v228) = (v262, v261, v265);
																		continue 'l60;
																	} else {
																		v233 = v261;
																		break 'b61;
																	}
																} else {
																	v233 = v261;
																	break 'b61;
																}
															} else {
																v233 = v261;
																break 'b61;
															}
														}
													} else {
														v233 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v234 = bic_r(v220, v209);
												v235 = v233;
												v236 = and_r(v234, v235);
												v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v210);
												v238 = orr_r(v209, v236);
												v239 = bic_r(v220, v238);
												v240 = any(&v239);
												if v240 {
													v273 = i2df3af30b6086034(cx, fp.wrapping_add(31744), v239[0], v239[1], v179[0], v179[1], v179[2], v179[3]);
													(v207, v208, v209, v210) = (v239, v273, v238, v237);
													continue 'l46;
												} else {
													(v213, v214) = (v238, v237);
													break 'b55;
												}
											} else {
												(v213, v214) = (v209, v210);
												break 'b55;
											}
										} else {
											(v213, v214) = (v209, v210);
											break 'b55;
										}
									}
									v215 = bic_r(v106, v213);
									v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v214);
									v96 = v216;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `merge_ranges_inner`, called.
pub(super) unsafe extern "C" fn i252e8dc2ef2a7477(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(83968), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(83968), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(83968), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					id7704c0d3c522aa5(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v67, v70, false);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i680594ae854a1e67(cx, fp.wrapping_add(83968), v102[0], v102[1], v116, v112[0], v112[1]);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(83968), v102[0], v102[1], v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v129 as u64); i0bbe45c827781826(cx, fp.wrapping_add(83968), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v105[2], v105[3], v134[0], v134[1]) };
					v137 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
					v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v144 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v102, 216);
					v146 = fla((fp as u64).wrapping_add(84152), 216);
					v147 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v149 = lda_u32_o(add64(v147, splat64(0u64 as u64)), v102);
					v152 = clt_r(v93, add_r(v149, splat(8u32 as u32)));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((fp as u64).wrapping_add(44800), 288);
						{ let c0: R<4> = splat64(v125 as u64); i0ab5fc010e07eaec(cx, fp.wrapping_add(83968), v153[0], v153[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						{ let c0: R<4> = splat64(v125 as u64); i03f6a07e8b7e96c8(cx, fp.wrapping_add(83968), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v157[0], v157[1], v157[2], v157[3], v93[0], v93[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(83968), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(83968), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v102, 216);
				v173 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
				v176 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v178 = lda_u32_o(add64(v176, splat64(4u64 as u64)), v102);
				v181 = clt_r(v93, mul_r(v174, v178));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((fp as u64).wrapping_add(67840), 480);
					{ let c0: R<4> = splat64(v125 as u64); i3d64503c4d881625(cx, fp.wrapping_add(83968), v182[0], v182[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					{ let c0: R<4> = splat64(v125 as u64); let c1: R<2> = bsl_r(v193, v141, v143); ic7a381b9c25169f7(cx, fp.wrapping_add(83968), v182[0], v182[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v185[0], v185[1], v185[2], v185[3], c1[0], c1[1], v93[0], v93[1]) };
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

/// `change_rows_header`'s chunk of every lane.
pub(super) unsafe fn i255323e2954ce05e(cx: Cx) {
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
	i3c5af75dcb4de206(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `enc_raw`, called.
pub(super) unsafe extern "C" fn i2556d7427f018dbd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v172 = fla((fp as u64).wrapping_add(0), 4);
		v173 = (fp as u64).wrapping_add(0);
		v174 = a1.wrapping_sub(v173);
		v175 = add64(v172, splat64(v174 as u64));
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v30 = add_r(v29, a2);
			v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v33 = ieba1a41687b24289(cx, fp.wrapping_add(13312), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], v30[0], v30[1], v32[0], v32[1]);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(v175, splat64(384u64 as u64));
					v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v73 = if25da36de4a0c65b(cx, fp.wrapping_add(13312), v44[0], v44[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1]);
					v74 = ieba1a41687b24289(cx, fp.wrapping_add(13312), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], v69[0], v69[1], v73[0], v73[1]);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `runs_first`, called.
pub(super) unsafe extern "C" fn i256042bb638b0faa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v2);
			v29 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = id1fbf54661db8b9f(cx, fp.wrapping_add(0), v2[0], v2[1], v8, a1[0], a1[1]);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `same_cols`, called.
pub(super) unsafe extern "C" fn i25c59ccaa78edd7b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v41: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i412bd789014d4bdb(cx, fp.wrapping_add(17408), v15[0], v15[1], a0, a1, a2[0], a2[1]);
				v20 = fla((fp as u64).wrapping_add(14080), 80);
				i071bde0aa29679b7(cx, fp.wrapping_add(17408), v15[0], v15[1], a0, v19[0], v19[1]);
				v22 = fla((fp as u64).wrapping_add(26112), 80);
				cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v15, 80);
				v24 = { let c0: R<2> = splat(v16 as u32); if127705edc45d57b(cx, fp.wrapping_add(17408), v15[0], v15[1], v20[0], v20[1], v20[2], v20[3], a2[0], a2[1], c0[0], c0[1]) };
				v25 = ie1691c7da75cbff1(cx, fp.wrapping_add(7680), v15[0], v15[1], a3, a4[0], a4[1], v16);
				v27 = ne64(v24, v25);
				v28 = and_r(v15, v27);
				v29 = bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v17);
				v30 = orr_r(v18, v28);
				v31 = bic_r(v15, v30);
				v32 = any(&v31);
				if v32 {
					v41 = v16.wrapping_add(1u32);
					if v32 {
						if ((v41 < a5)) {
							(v15, v16, v17, v18) = (v31, v41, v29, v30);
							continue 'l3;
						} else {
							(v34, v35) = (v30, v29);
							break 'b4;
						}
					} else {
						(v34, v35) = (v30, v29);
						break 'b4;
					}
				} else {
					(v34, v35) = (v30, v29);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v36 = bic_r(v2, v34);
	return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
}

/// `ix_less`, called.
pub(super) unsafe extern "C" fn i25ca0e34c9a3eeb8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(v19); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(v21); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = { let c0: R<2> = sub_r(v20, v42); if25da36de4a0c65b(cx, fp.wrapping_add(12288), v34[0], v34[1], v41[0], v41[1], v41[2], v41[3], c0[0], c0[1]) };
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = { let c0: R<2> = bsl_r(v34, { let w0 = words2(a1); let w1 = words2(v46); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])); ieba1a41687b24289(cx, fp.wrapping_add(12288), v34[0], v34[1], v45[0], v45[1], v45[2], v45[3], c0[0], c0[1], v44[0], v44[1]) };
					v49 = lda_u32(v18, v34);
					v51 = { let c0: R<2> = bsl_r(v34, { let w0 = words2(a2); let w1 = words2(v49); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])); ieba1a41687b24289(cx, fp.wrapping_add(12288), v34[0], v34[1], v45[0], v45[1], v45[2], v45[3], c0[0], c0[1], v44[0], v44[1]) };
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 2])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = { let c0: R<2> = bsl_r(v110, { let w0 = words2(a1); let w1 = words2(v124); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])); ieba1a41687b24289(cx, fp.wrapping_add(12288), v110[0], v110[1], v123[0], v123[1], v123[2], v123[3], c0[0], c0[1], v122[0], v122[1]) };
										v127 = lda_u32(v18, v110);
										v129 = { let c0: R<2> = bsl_r(v110, { let w0 = words2(a2); let w1 = words2(v127); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])); ieba1a41687b24289(cx, fp.wrapping_add(12288), v110[0], v110[1], v123[0], v123[1], v123[2], v123[3], c0[0], c0[1], v122[0], v122[1]) };
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
					v162 = lo::<2, 4>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_tape_parent`, called.
pub(super) unsafe extern "C" fn i25da5c90b3a07db2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v35: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v42: R<2>;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v18 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ic6a8b3a88cd9cc8c(cx, fp.wrapping_add(1536), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v3, v27);
		v30 = any(&v29);
		if v30 {
			v32 = i8a27a625924ebe2d(cx, fp.wrapping_add(3584), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v37, v38) = (v29, v32);
			'l6: loop {
				'b12: {
					v39 = any(&v37);
					if v39 {
						v47 = ne64(and_r(v38, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v48 = and_r(v37, v47);
						v49 = any(&v48);
						if v49 {
							v53 = { let c0: R<2> = (lo::<2, 4>(v38)); i8a27a625924ebe2d(cx, fp.wrapping_add(3584), v48[0], v48[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], c0[0], c0[1]) };
							v54 = bsl_w(v48, v53, v38);
							(v37, v38) = (v48, v54);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_r(v29, (lo::<2, 4>(v38)), v28);
				v35 = v42;
				break 'b7;
			}
		} else {
			v35 = v28;
			break 'b7;
		}
	}
	return v35;
}

/// `rr_entry`, called.
pub(super) unsafe extern "C" fn i2622886fb706ae2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = ia10e9d9d859f93d6(cx, fp.wrapping_add(1024), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], a1[0], a1[1]);
			v25 = lda_u32_o(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i6da572ae8aebd7b2(cx, fp.wrapping_add(0), v0[0], v0[1], v8, a1[0], a1[1]);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

