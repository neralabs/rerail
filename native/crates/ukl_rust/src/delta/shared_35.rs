//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_put`, called.
pub(super) unsafe extern "C" fn i695dc5bb2383e555(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v1: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v119: u64;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v114: R<2>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(36u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((fp as u64).wrapping_add(3328), 4);
				zrow((fp as u64).wrapping_add(3328), &v36, 36);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v42 = fla((fp as u64).wrapping_add(3456), 4);
				{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v44 = fla((fp as u64).wrapping_add(3584), 4);
				{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v46 = fla((fp as u64).wrapping_add(3712), 4);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v48 = fla((fp as u64).wrapping_add(3840), 4);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v50 = fla((fp as u64).wrapping_add(3968), 4);
				{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v52 = fla((fp as u64).wrapping_add(4096), 4);
				{ let v = splat(2u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v54 = fla((fp as u64).wrapping_add(4224), 4);
				{ let v = splat(2u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v56 = fla((fp as u64).wrapping_add(4352), 4);
				{ let v = splat(6u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v36, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v119 = v30.wrapping_shl(5u64 as u32);
				v59 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v119 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v60 = add64(a0, splat64(72u64 as u64));
				v62 = add64(v60, splat64(v29.wrapping_mul(8u64) as u64));
				v63 = lda_u64(v62, v36);
				v64 = lda_u32(v31, v36);
				{ let c0: R<2> = splat(0u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v36[0], v36[1], v63[0], v63[1], v63[2], v63[3], v64[0], v64[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
				v66 = lda_u64(v62, v36);
				v67 = lda_u32(v31, v36);
				{ let c0: R<2> = splat(1u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v36[0], v36[1], v66[0], v66[1], v66[2], v66[3], v67[0], v67[1], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3]) };
				v70 = cgt_r(v59, splat(2u32 as u32));
				v71 = and_r(v36, v70);
				v72 = any(&v71);
				if v72 {
					v80 = lda_u64(v62, v71);
					v81 = lda_u32(v31, v71);
					{ let c0: R<2> = splat(2u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v71[0], v71[1], v80[0], v80[1], v80[2], v80[3], v81[0], v81[1], c0[0], c0[1], a4[0], a4[1], a4[2], a4[3]) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v86 = cgt_r(v59, splat(3u32 as u32));
				v87 = and_r(v36, v86);
				v88 = any(&v87);
				if v88 {
					v90 = lda_u64(v62, v87);
					v91 = lda_u32(v31, v87);
					{ let c0: R<2> = splat(3u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v87[0], v87[1], v90[0], v90[1], v90[2], v90[3], v91[0], v91[1], c0[0], c0[1], a5[0], a5[1], a5[2], a5[3]) };
					v93 = lda_u64(v62, v87);
					v94 = lda_u32(v31, v87);
					{ let c0: R<2> = splat(4u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v87[0], v87[1], v93[0], v93[1], v93[2], v93[3], v94[0], v94[1], c0[0], c0[1], a6[0], a6[1], a6[2], a6[3]) };
					v96 = lda_u64(v62, v87);
					v97 = lda_u32(v31, v87);
					{ let c0: R<2> = splat(5u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v87[0], v87[1], v96[0], v96[1], v96[2], v96[3], v97[0], v97[1], c0[0], c0[1], a7[0], a7[1], a7[2], a7[3]) };
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v101 = lda_u64(v62, v36);
			v102 = lda_u32(v31, v36);
			v104 = lda_u32(add64(a0, splat64(148u64 as u64)), v36);
			v106 = lda_u64_o(add64(v101, splat64(600u64 as u64)), v36);
			sta_u32_o(add64(v101, add64(v106, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 2])))), v36, v104);
			i547a68874960ae16(cx, fp.wrapping_add(4608), v36[0], v36[1], v101[0], v101[1], v101[2], v101[3], v102[0], v102[1], v104[0], v104[1]);
			v114 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v114, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v75 = add64(a0, splat64(v30 as u64));
	v76 = lda_u32(v75, v1);
	sta_u32(v75, v1, add_r(v76, splat(1u32 as u32)));
	return ;
}

/// `ch_pv_rel`, called.
pub(super) unsafe extern "C" fn i697f6b3e212b85fb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v13: i64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: u32;
	let mut v32: u32;
	let mut v36: i64;
	let mut v39: R<2>;
	let mut v40: i64;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: u32;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v19 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = ceq_r(a3, splat(4294967294u32 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			v30 = (((a1.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
			v36 = (((v32 | 4u32.wrapping_mul(v30).wrapping_add(2u32))) as i64);
			(v39, v40) = (v24, v36);
			break 'b3;
		} else {
			(v39, v40) = (v6, v13);
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); i4be522ee21fb967e(cx, fp.wrapping_add(10240), v41[0], v41[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a3[0], a3[1]) };
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v41, v46);
				v48 = any(&v47);
				if v48 {
					v53 = add_r(v44, splat(8u32 as u32));
					v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v47, v53), 1);
					v58 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
					v63 = bsl_w(v47, cat_w(orr_r(splat(v58 as u32), add_r(mul_r(splat(4u32 as u32), v56), splat(0u32 as u32))), R([vdupq_n_u32(0); 2])), splat64(v40 as u64));
					v64 = orr_r(v39, v47);
					(v67, v68) = (v64, v63);
					break 'b9;
				} else {
					(v67, v68) = (v39, splat64(v40 as u64));
					break 'b9;
				}
			}
			v69 = bic_r(v41, v67);
			v70 = any(&v69);
			if v70 {
				v73 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v69);
				v74 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(10240), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v73[0], v73[1], a3[0], a3[1], c0[0], c0[1]) };
				v75 = bsl_w(v69, v74, v68);
				v51 = v75;
				break 'b8;
			} else {
				v51 = v68;
				break 'b8;
			}
		} else {
			v51 = splat64(v40 as u64);
			break 'b8;
		}
	}
	return v51;
}

/// `merge_place_items_n`, called.
pub(super) unsafe extern "C" fn i69c15146b8aad864(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		ia0a211cf326833a8(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26112), v2[0], v2[1], v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_ranges_items`'s chunk of every lane.
pub(super) unsafe fn i69e08b2ccf361f24(cx: Cx) {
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
	ife5dc880bb1a5d66(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_head_clear_inner`, called.
pub(super) unsafe extern "C" fn i69f5ffb5ad6802bc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: u64;
	let mut v117: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v192: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: R<2>;
	let mut v229: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<2>;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v303: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<2>;
	let mut v340: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<2>;
	let mut v377: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v394: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v14[0], v14[1]);
	v67 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v14[0], v14[1], a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v14[0], v14[1], v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v116 = v81.wrapping_add(20u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v117.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v124 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v125 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v124);
						v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = 320u32.wrapping_add(v127);
						v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
						v135 = v132;
						break 'b12;
					} else {
						v135 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v137 = clt_r(v104, splat(v135 as u32));
					v138 = and_r(v113, v137);
					v139 = any(&v138);
					if v139 {
						v141 = v78.wrapping_add(20u64);
						v142 = (((v141 as u64)) as *const u32).read_unaligned();
						v143 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v138[0], v138[1], v64, v142);
						v144 = (((v141 as u64)) as *const u32).read_unaligned();
						v145 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v138[0], v138[1], v64, v144);
						v147 = (((v145.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v149, 1, v138, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v155.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v161 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v162 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v161);
						v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v165 = 320u32.wrapping_add(v164);
						v167 = (((v162.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v169 = v165.wrapping_sub(v167).checked_div(4u32).unwrap_or(0);
						v172 = v169;
						break 'b18;
					} else {
						v172 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v174 = clt_r(v104, splat(v172 as u32));
					v175 = and_r(v113, v174);
					v176 = any(&v175);
					if v176 {
						v178 = v78.wrapping_add(24u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v175[0], v175[1], v64, v179);
						v181 = (((v178 as u64)) as *const u32).read_unaligned();
						v182 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v175[0], v175[1], v64, v181);
						v184 = (((v182.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v180 as u64))) as *mut u8, v186, 1, v175, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v192 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v198 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v199 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v198);
						v201 = (((v199.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v202 = 320u32.wrapping_add(v201);
						v204 = (((v199.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v206 = v202.wrapping_sub(v204).checked_div(4u32).unwrap_or(0);
						v209 = v206;
						break 'b24;
					} else {
						v209 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v211 = clt_r(v104, splat(v209 as u32));
					v212 = and_r(v113, v211);
					v213 = any(&v212);
					if v213 {
						v215 = v78.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v212[0], v212[1], v64, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v212[0], v212[1], v64, v218);
						v221 = (((v219.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v217 as u64))) as *mut u8, v223, 1, v212, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v229 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v229.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v235 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v236 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v235);
						v238 = (((v236.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v239 = 320u32.wrapping_add(v238);
						v241 = (((v236.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v243 = v239.wrapping_sub(v241).checked_div(4u32).unwrap_or(0);
						v246 = v243;
						break 'b30;
					} else {
						v246 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v248 = clt_r(v104, splat(v246 as u32));
					v249 = and_r(v113, v248);
					v250 = any(&v249);
					if v250 {
						v252 = v78.wrapping_add(32u64);
						v253 = (((v252 as u64)) as *const u32).read_unaligned();
						v254 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v249[0], v249[1], v64, v253);
						v255 = (((v252 as u64)) as *const u32).read_unaligned();
						v256 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v249[0], v249[1], v64, v255);
						v258 = (((v256.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v260 = add_r(splat(v258 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v254 as u64))) as *mut u8, v260, 1, v249, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v266 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v266.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v272 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v273 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v272);
						v275 = (((v273.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v276 = 320u32.wrapping_add(v275);
						v278 = (((v273.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v280 = v276.wrapping_sub(v278).checked_div(4u32).unwrap_or(0);
						v283 = v280;
						break 'b36;
					} else {
						v283 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v285 = clt_r(v104, splat(v283 as u32));
					v286 = and_r(v113, v285);
					v287 = any(&v286);
					if v287 {
						v289 = v78.wrapping_add(36u64);
						v290 = (((v289 as u64)) as *const u32).read_unaligned();
						v291 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v286[0], v286[1], v64, v290);
						v292 = (((v289 as u64)) as *const u32).read_unaligned();
						v293 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v286[0], v286[1], v64, v292);
						v295 = (((v293.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v297 = add_r(splat(v295 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v291 as u64))) as *mut u8, v297, 1, v286, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v303 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v303.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v309 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v310 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v309);
						v312 = (((v310.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v313 = 320u32.wrapping_add(v312);
						v315 = (((v310.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v317 = v313.wrapping_sub(v315).checked_div(4u32).unwrap_or(0);
						v320 = v317;
						break 'b42;
					} else {
						v320 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v322 = clt_r(v104, splat(v320 as u32));
					v323 = and_r(v113, v322);
					v324 = any(&v323);
					if v324 {
						v326 = v78.wrapping_add(40u64);
						v327 = (((v326 as u64)) as *const u32).read_unaligned();
						v328 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v323[0], v323[1], v64, v327);
						v329 = (((v326 as u64)) as *const u32).read_unaligned();
						v330 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v323[0], v323[1], v64, v329);
						v332 = (((v330.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v334 = add_r(splat(v332 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v328 as u64))) as *mut u8, v334, 1, v323, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v340 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v340.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v346 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v347 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v346);
						v349 = (((v347.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v350 = 320u32.wrapping_add(v349);
						v352 = (((v347.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v354 = v350.wrapping_sub(v352).checked_div(4u32).unwrap_or(0);
						v357 = v354;
						break 'b48;
					} else {
						v357 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v359 = clt_r(v104, splat(v357 as u32));
					v360 = and_r(v113, v359);
					v361 = any(&v360);
					if v361 {
						v363 = v78.wrapping_add(44u64);
						v364 = (((v363 as u64)) as *const u32).read_unaligned();
						v365 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v360[0], v360[1], v64, v364);
						v366 = (((v363 as u64)) as *const u32).read_unaligned();
						v367 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v360[0], v360[1], v64, v366);
						v369 = (((v367.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v371 = add_r(splat(v369 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v365 as u64))) as *mut u8, v371, 1, v360, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v377 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v377.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v383 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v384 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v113[0], v113[1], v64, v383);
						v386 = (((v384.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v387 = 320u32.wrapping_add(v386);
						v389 = (((v384.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v391 = v387.wrapping_sub(v389).checked_div(4u32).unwrap_or(0);
						v394 = v391;
						break 'b54;
					} else {
						v394 = 0u32;
						break 'b54;
					}
				}
				v396 = clt_r(v104, splat(v394 as u32));
				v397 = and_r(v113, v396);
				v398 = any(&v397);
				if v398 {
					v400 = v78.wrapping_add(48u64);
					v401 = (((v400 as u64)) as *const u32).read_unaligned();
					v402 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v397[0], v397[1], v64, v401);
					v403 = (((v400 as u64)) as *const u32).read_unaligned();
					v404 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v397[0], v397[1], v64, v403);
					v406 = (((v404.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v408 = add_r(splat(v406 as u32), mul_r(splat(4u32 as u32), v104));
					stg_u32_o((0u64.wrapping_add((v402 as u64))) as *mut u8, v408, 1, v397, splat(0u32 as u32));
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

/// `clif_rel_key_mix`, called.
pub(super) unsafe extern "C" fn i6a4c51a5461a99c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v23 = orr_r(v21, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v24 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v26 = orr_r(v24, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v36 = eor_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v38 = eor_r(v34, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v40 = eor_r(v36, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i4037287f00aa27c2(cx, fp.wrapping_add(0), v4[0], v4[1], v11, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `consolidate_sort_items_n`, called.
pub(super) unsafe extern "C" fn i6a80d0d3646201c0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	ia0a211cf326833a8(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, a1, a2, true);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = ifb64803d849ff25c(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26624), v3[0], v3[1], v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = ifb64803d849ff25c(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, v31);
	v33 = iaf996a846211e6ff(cx, fp.wrapping_add(26624), v3[0], v3[1], v12, v22, a5);
	v35 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = ifb64803d849ff25c(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, v35);
	v38 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = ib64a6b5b809728c1(cx, fp.wrapping_add(26624), v3[0], v3[1], v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `layer_part_rows`, called.
pub(super) unsafe extern "C" fn i6abc254f8f17507a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((fp as u64).wrapping_add(2816), 4);
		zrow((fp as u64).wrapping_add(2816), &v1, 8);
		{ let v = splat(v15 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v27 = fla((fp as u64).wrapping_add(2944), 4);
		{ let v = splat(v17 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = id090ea0945b06e55(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = v43; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v40, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v45 = fla((fp as u64).wrapping_add(3584), 4);
						cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = idfe3e20cc9cdb634(cx, fp.wrapping_add(5632), v50[0], v50[1], v23, 0u32, v37[0], v37[1], 4u32, 0u64);
					{ let v = add_r(splat(v15 as u32), (lo::<2, 4>(v53))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v50, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v59 = idfe3e20cc9cdb634(cx, fp.wrapping_add(5632), v50[0], v50[1], v23, 0u32, v37[0], v37[1], 2u32, 0u64);
					{ let v = add_r(v58, (lo::<2, 4>(v59))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v50, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(3584), 4);
					cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((fp as u64).wrapping_add(3584), 4);
	cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `house_probe_inner`, called.
pub(super) unsafe extern "C" fn i6abd27fedeac2b4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v113: R<2>;
	let mut v110: u32;
	let mut v111: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u32;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v130: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v127: R<2>;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v170: R<2>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v171: u32;
	let mut v189: R<2>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(30208), v9[0], v9[1]);
	v64 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i21caf6f2fed31640(cx, fp.wrapping_add(30208), v9[0], v9[1], a29);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i7ae4700ab417ae6a(cx, fp.wrapping_add(30208), v9[0], v9[1], v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v87 = a29.wrapping_sub(v71);
			v89 = ceq_r(a30, splat(0u32 as u32));
			v90 = and_r(v9, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v93 = a27.wrapping_add(0u64);
					v98 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = (v87 >= v98);
					if v99 {
						v113 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v110 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v111 = (v110 != 0u32);
							if v111 {
								v126 = splat(if v111 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v122 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v124 = bsl_r(v90, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
								v126 = v124;
								break 'b13;
							}
						}
						v127 = bsl_r(v90, v126, splat(if v99 { u32::MAX } else { 0 }));
						v113 = v127;
						break 'b8;
					}
				}
				v114 = v113;
				v115 = bic_r(v90, v114);
				v117 = (words2(bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)))[first(&v90) & 7] as u32);
				(((v93 as u64)) as *mut u32).write_unaligned(v117);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v104 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v105 = (v104 != 0u32);
		if v105 {
			return ;
		} else {
			'b16: {
				v130 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v78 as u64) as *const u8, (v130 as u64) as *mut u8, 144);
				v132 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
				v135 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(36864), v9[0], v9[1], v132, v135);
				v137 = (((v78 as u64)) as *const u64).read_unaligned();
				v139 = v136.wrapping_add(((v137 as u64)));
				v141 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v9[0], v9[1], v61, v141);
				v144 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v9[0], v9[1], v61, v144);
				v147 = (((v139.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v147 < v149)) {
					v154 = v147;
					break 'b16;
				} else {
					v154 = v149;
					break 'b16;
				}
			}
			'b19: {
				v156 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v158 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v156 < v158)) {
					v163 = v156;
					break 'b19;
				} else {
					v163 = v158;
					break 'b19;
				}
			}
			(v165, v166, v167) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v168 = any(&v165);
					if v168 {
						v174 = clt_r(v166, splat(v154 as u32));
						v175 = and_r(v165, v174);
						v176 = any(&v175);
						if v176 {
							v179 = (fp as u64).wrapping_add(21000);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = { let c0: R<2> = splat(v163 as u32); id1064d79a31c16ed(cx, fp.wrapping_add(30208), v175[0], v175[1], v61, v142, v145, c0[0], c0[1], v180, v166[0], v166[1]) };
							v182 = v181;
							v183 = bic_r(v175, v182);
							v186 = bsl_r(v175, add_r(v167, bsl_r(v183, splat(0u32 as u32), splat(1u32 as u32))), v167);
							if v176 {
								v189 = add_r(v166, splat(a31 as u32));
								(v165, v166, v167) = (v175, v189, v186);
								continue 'l20;
							} else {
								v170 = v186;
								break 'b25;
							}
						} else {
							v170 = v167;
							break 'b25;
						}
					} else {
						v170 = v167;
						break 'b25;
					}
				}
				'b30: {
					v171 = ie37235c5b47f07a6(cx, fp.wrapping_add(30208), v9[0], v9[1], v170[0], v170[1], a30[0], a30[1], a31, a27);
					if v91 {
						v192 = a28.wrapping_add(0u64);
						v193 = i76ea9d4889931dc6(cx, fp.wrapping_add(30208), v90[0], v90[1], v145, v171);
						(((v192 as u64)) as *mut u32).write_unaligned(v193);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v199 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v154)) {
					(v202, v203) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v204 = add_r(splat(v202 as u32), a30);
							v205 = clt_r(v204, splat(v154 as u32));
							v206 = v205;
							v207 = and_r(v9, v206);
							v208 = any(&v207);
							if v208 {
								v212 = (fp as u64).wrapping_add(21000);
								v213 = (((v212 as u64)) as *const u32).read_unaligned();
								v214 = i00b97a1065f158fb(cx, fp.wrapping_add(30208), v207[0], v207[1], v61, v142, v145, v163, v213, v204[0], v204[1]);
								v215 = bsl_r(v207, v214, v205);
								v218 = v215;
								break 'b36;
							} else {
								v218 = v205;
								break 'b36;
							}
						}
						'b41: {
							v219 = v218;
							v220 = bic_r(v9, v219);
							v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
							v222 = fla((fp as u64).wrapping_add(28416), 8);
							v223 = fla((fp as u64).wrapping_add(28672), 8);
							i3d4fd505a370fe8b(cx, fp.wrapping_add(30208), v9[0], v9[1], v221[0], v221[1], a30[0], a30[1], a31, a27);
							v225 = fla((fp as u64).wrapping_add(33280), 8);
							cpyb((fp as u64).wrapping_add(28672), (fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(28672), &v9, 8);
							v228 = cne_r(v221, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v199 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v199 as u32), v203);
									v236 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v235, v236);
									if v233 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v232, v245), 1);
											{ let c0: R<2> = splat(v241 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(30208), v232[0], v232[1], v145, v237[0], v237[1], c0[0], c0[1], v248[0], v248[1], v248[2], v248[3]) };
											if v233 {
												v255 = v241.wrapping_add(1u32);
												if v233 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = ie1691c7da75cbff1(cx, fp.wrapping_add(30208), v232[0], v232[1], v139, v204[0], v204[1], v263);
											{ let c0: R<2> = splat(v264 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(30208), v232[0], v232[1], v145, v237[0], v237[1], c0[0], c0[1], v265[0], v265[1], v265[2], v265[3]) };
											if v233 {
												v280 = v263.wrapping_add(1u32);
												if v233 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words2(v270); stj_u32(v232, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								{ let c0: R<2> = splat((1i64 as i32) as u32); i8103ce9591db82a5(cx, fp.wrapping_add(31744), v232[0], v232[1], v145, v237[0], v237[1], c0[0], c0[1]) };
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v208 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204)), splat(32u32 as u32));
								v292 = add64(splat64(v142 as u64), cat_w(v290, R([vdupq_n_u32(0); 2])));
								v293 = bic_r(v207, v231);
								{ let i = words2(v290); stj_u32(v207, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v203, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v202.wrapping_add(a31);
							if v301 {
								if ((v303 < v154)) {
									(v202, v203) = (v303, v300);
									continue 'l33;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `wave_join_write_inner`, called.
pub(super) unsafe extern "C" fn i6ad73a7ecc31b110(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v14: R<2>;
	let mut v56: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u64;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v243: R<2>;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u64;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v288: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v303: u32;
	let mut v304: u64;
	let mut v305: u64;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v315: R<2>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(27136), v14[0], v14[1]);
	v69 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v14[0], v14[1], a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v14[0], v14[1], v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				v119 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v120 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v115[0], v115[1], v66, v119);
				v122 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v123 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v115[0], v115[1], v66, v122);
				v125 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v125 as u32), v106), splat(3u32 as u32))));
				v132 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v115, v129), 1);
				v133 = (((v83 as u64)) as *const u32).read_unaligned();
				v136 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(2u32 as u32));
				v137 = and_r(v115, v136);
				v138 = orr_r(v114, v137);
				v139 = bic_r(v115, v138);
				v140 = any(&v139);
				if v140 {
					v143 = v80.wrapping_add(20u64);
					v144 = (((v143 as u64)) as *const u32).read_unaligned();
					v145 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v139[0], v139[1], v66, v144);
					v146 = v83.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ic8ea737f90dddafa(cx, fp.wrapping_add(27136), v139[0], v139[1], v120, v145, v123, v106[0], v106[1], v133, 2u32, v147);
					v150 = ceq_r(v148, splat(4294967295u32 as u32));
					v151 = and_r(v139, v150);
					v152 = orr_r(v138, v151);
					v153 = bic_r(v139, v152);
					v154 = any(&v153);
					if v154 {
						'b16: {
							v157 = (fp as u64).wrapping_add(21248);
							v158 = v80.wrapping_add(24u64);
							v159 = (((v158 as u64)) as *const u32).read_unaligned();
							v160 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v159);
							v162 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v163 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v162);
							v165 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v166 = (((v146 as u64)) as *const u32).read_unaligned();
							v168 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v169 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v168);
							v170 = (fp as u64).wrapping_add(23040);
							i18dec6e21a19207b(cx, fp.wrapping_add(27136), v153[0], v153[1], v80, v160, v163, 8u32, v165, v166, v169);
							v172 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v172 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
							core::ptr::copy((v170 as u64) as *const u8, (v157 as u64) as *mut u8, 56);
							v175 = { let c0: R<4> = splat64(v120 as u64); if8894e0e96c85c6d(cx, fp.wrapping_add(27136), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], v123, v106[0], v106[1], v133) };
							v176 = v175;
							v177 = and_r(v153, v176);
							v178 = bic_r(v153, v176);
							v179 = any(&v177);
							if v179 {
								v183 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v184 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v177[0], v177[1], v66, v183);
								v187 = v184;
								break 'b16;
							} else {
								v187 = v59;
								break 'b16;
							}
						}
						'b19: {
							v188 = any(&v178);
							if v188 {
								v191 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v192 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v178[0], v178[1], v66, v191);
								v193 = bsl_w(v178, splat64(v192 as u64), splat64(v187 as u64));
								v196 = v193;
								break 'b19;
							} else {
								v196 = splat64(v187 as u64);
								break 'b19;
							}
						}
						v197 = and_r(v132, splat(268435455u32 as u32));
						v198 = v80.wrapping_add(8u64);
						v199 = (((v198 as u64)) as *const u32).read_unaligned();
						v200 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v199);
						v201 = v80.wrapping_add(12u64);
						v202 = (((v201 as u64)) as *const u32).read_unaligned();
						v203 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v202);
						v204 = (((v143 as u64)) as *const u32).read_unaligned();
						v205 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v204);
						v206 = (((v158 as u64)) as *const u32).read_unaligned();
						v207 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v206);
						v208 = i71279da4d4e85368(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v120, v200, v203, v205, v207, v157, v123, v106[0], v106[1], v148[0], v148[1], 2u32);
						v209 = (((v198 as u64)) as *const u32).read_unaligned();
						v210 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v209);
						v211 = (((v201 as u64)) as *const u32).read_unaligned();
						v212 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v211);
						v213 = (((v143 as u64)) as *const u32).read_unaligned();
						v214 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v213);
						v215 = (((v158 as u64)) as *const u32).read_unaligned();
						v216 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v153[0], v153[1], v66, v215);
						v217 = { let c0: R<4> = splat64(v66 as u64); let c1: R<4> = splat64(v120 as u64); let c2: R<4> = splat64(v210 as u64); let c3: R<4> = splat64(v212 as u64); let c4: R<4> = splat64(v214 as u64); let c5: R<4> = splat64(v216 as u64); let c6: R<4> = splat64(v157 as u64); let c7: R<4> = splat64(v123 as u64); i1073ce64773d34ac(cx, fp.wrapping_add(27136), v153[0], v153[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], c7[0], c7[1], c7[2], c7[3], v106[0], v106[1], v148[0], v148[1], 2u32, v196[0], v196[1], v196[2], v196[3], v197[0], v197[1]) };
						v218 = add_r(v197, v217);
						(v220, v221) = (v153, v218);
						'l20: loop {
							'b25: {
								v222 = any(&v220);
								if v222 {
									v233 = clt_r(v221, add_r(v197, v208));
									v234 = and_r(v220, v233);
									v235 = any(&v234);
									if v235 {
										if77b43e6502c7ca4(cx, fp.wrapping_add(27136), v234[0], v234[1], v196[0], v196[1], v196[2], v196[3], v221[0], v221[1]);
										v239 = bic_r(v234, v152);
										v240 = any(&v239);
										if v240 {
											v243 = add_r(v221, splat(1u32 as u32));
											(v220, v221) = (v239, v243);
											continue 'l20;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							'b32: {
								v224 = ceq_r(v175, R([vdupq_n_u32(0); 2]));
								v226 = and_r(v224, cne_r(v217, splat(0u32 as u32)));
								v227 = v226;
								v228 = and_r(v153, v227);
								v229 = any(&v228);
								if v229 {
									v246 = (((v158 as u64)) as *const u32).read_unaligned();
									v247 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v228[0], v228[1], v66, v246);
									v248 = v247.wrapping_add(328u64);
									v249 = { let mut b = bits(&v228); let mut o = [0; 8]; if b != 0 { let a = [(v248 as u64); 8]; let xs = words2(v217);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v252 = clt_r(add_r(v249, v217), v249);
									v253 = and_r(v228, v252);
									v254 = any(&v253);
									if v254 {
										{ let b = bits(&v253); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v248.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b32;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							'b35: {
								if v229 {
									v262 = { let c0: R<4> = splat64(v120 as u64); if74bcd96d74e61d8(cx, fp.wrapping_add(27136), v228[0], v228[1], c0[0], c0[1], c0[2], c0[3], v148[0], v148[1]) };
									v263 = bsl_r(v228, v262, v226);
									v266 = v263;
									break 'b35;
								} else {
									v266 = v226;
									break 'b35;
								}
							}
							'b40: {
								v267 = v266;
								v268 = and_r(v153, v267);
								v269 = any(&v268);
								if v269 {
									v271 = (((v158 as u64)) as *const u32).read_unaligned();
									v272 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v268[0], v268[1], v66, v271);
									v273 = v272.wrapping_add(376u64);
									v274 = { let mut b = bits(&v268); let mut o = [0; 8]; if b != 0 { let a = [(v273 as u64); 8]; let xs = words2(v217);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v277 = clt_r(add_r(v274, v217), v274);
									v278 = and_r(v268, v277);
									v279 = any(&v278);
									if v279 {
										{ let b = bits(&v278); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v273.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b40;
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
							'b43: {
								v282 = v224;
								v283 = and_r(v153, v282);
								v284 = bic_r(v153, v282);
								v285 = any(&v283);
								if v285 {
									v291 = (((v143 as u64)) as *const u32).read_unaligned();
									v292 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v283[0], v283[1], v66, v291);
									v293 = i3a26e1ff38c080aa(cx, fp.wrapping_add(27136), v283[0], v283[1], v66, v120, v292, v157, v123, v106[0], v106[1], v148[0], v148[1]);
									v296 = v293;
									break 'b43;
								} else {
									v296 = splat(v56 as u32);
									break 'b43;
								}
							}
							v297 = bsl_r(v284, splat(0u32 as u32), v296);
							v299 = cne_r(v297, splat(0u32 as u32));
							v300 = and_r(v153, v299);
							v301 = any(&v300);
							if v301 {
								v303 = (((v158 as u64)) as *const u32).read_unaligned();
								v304 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v300[0], v300[1], v66, v303);
								v305 = v304.wrapping_add(336u64);
								v306 = { let mut b = bits(&v300); let mut o = [0; 8]; if b != 0 { let a = [(v305 as u64); 8]; let xs = words2(v297);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v309 = clt_r(add_r(v306, v297), v306);
								v310 = and_r(v300, v309);
								v311 = any(&v310);
								if v311 {
									{ let b = bits(&v310); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
									return ;
								} else {
									return ;
								}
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
		}
	}
}

/// `po_range`, called.
pub(super) unsafe extern "C" fn i6b13bbed910abb6a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v5: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: u64;
	let mut v316: R<4>;
	let mut v13: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v317: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v318: u64;
	let mut v59: R<4>;
	let mut v319: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v160: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v310: u32;
	let mut v171: R<4>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v196: R<2>;
	let mut v198: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v244: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v251: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v285: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v292: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	'b3: {
		v5 = k;
		v313 = fla((fp as u64).wrapping_add(0), 4);
		v314 = (fp as u64).wrapping_add(0);
		v315 = a4.wrapping_sub(v314);
		v316 = add64(v313, splat64(v315 as u64));
		v13 = 0u32;
		v23 = lda_u64(a1, v5);
		v24 = add64(a1, splat64(72u64 as u64));
		v25 = lda_u64(a1, v5);
		v26 = if96168648d74a46c(cx, fp.wrapping_add(15360), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v25[0], v25[1], v25[2], v25[3], v24[0], v24[1], v24[2], v24[3], a2[0], a2[1]);
		v27 = i43804a4494385c3b(cx, fp.wrapping_add(15360), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], v23[2], v23[3], v24[0], v24[1], v24[2], v24[3], v26[0], v26[1]);
		v28 = v27;
		v29 = and_r(v5, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i3138d74fcb41d353(cx, fp.wrapping_add(15360), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
			v34 = bsl_r(v29, ceq_r(v32, splat(1u32 as u32)), v27);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v27;
			break 'b3;
		}
	}
	'b6: {
		v38 = i232b25971a914f9f(cx, fp.wrapping_add(15360), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v40 = orr_r(ceq_r(v38, R([vdupq_n_u32(0); 2])), v37);
		v41 = v40;
		v42 = bic_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			v45 = fla((fp as u64).wrapping_add(11776), 4);
			v317 = (fp as u64).wrapping_add(11776);
			v46 = i492eb07cb37c0893(cx, fp.wrapping_add(15360), v42[0], v42[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v317);
			v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v46.0[r]); r += 1; } R(_o) };
			v49 = bsl_r(v42, cgt_r(v47, splat(2u32 as u32)), v40);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v40;
			break 'b6;
		}
	}
	'b11: {
		v53 = v52;
		v54 = and_r(v5, v53);
		v55 = bic_r(v5, v54);
		v56 = any(&v55);
		if v56 {
			'b12: {
				v58 = fla((fp as u64).wrapping_add(12032), 4);
				v318 = (fp as u64).wrapping_add(12032);
				v59 = fla((fp as u64).wrapping_add(12288), 4);
				v319 = (fp as u64).wrapping_add(12288);
				v60 = if0eca11b164ec80b(cx, fp.wrapping_add(15360), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v318, v319);
				v61 = ceq_r(v60, splat(4294967295u32 as u32));
				v62 = v61;
				v63 = bic_r(v55, v62);
				v64 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v65 = ceq_r(v64, splat(4294967295u32 as u32));
				v66 = v65;
				v67 = and_r(v63, v66);
				v68 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v71 = orr_r(v61, and_r(v65, ceq_r(v68, splat(4294967295u32 as u32))));
				v72 = v71;
				v73 = bic_r(v55, v72);
				v74 = any(&v73);
				if v74 {
					v79 = i21d7ec218d7c3ec9(cx, fp.wrapping_add(15360), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
					v80 = bsl_r(v73, v79, v71);
					v83 = v80;
					break 'b12;
				} else {
					v83 = v71;
					break 'b12;
				}
			}
			v84 = v83;
			v85 = and_r(v55, v84);
			v86 = orr_r(v54, v85);
			v87 = bic_r(v55, v86);
			v88 = any(&v87);
			if v88 {
				(v92, v93, v94, v95) = (v87, 0u32, v86, splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v96 = any(&v92);
						if v96 {
							v104 = lda_u32(add64(a1, splat64(52u64 as u64)), v92);
							v106 = clt_r(splat(v93 as u32), v104);
							v107 = and_r(v92, v106);
							v108 = any(&v107);
							if v108 {
								'b23: {
									v111 = (v93 as u64);
									v114 = ne64(and_r(shr64(a3, (v111 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v115 = v114;
									v116 = bic_r(v107, v115);
									v117 = any(&v116);
									if v117 {
										v120 = { let c0: R<2> = splat(v93 as u32); i359f8b8d024ef1e1(cx, fp.wrapping_add(15360), v116[0], v116[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
										v121 = lda_u64(a1, v116);
										v123 = lda_u32(add64(v121, splat64(424u64 as u64)), v116);
										v126 = bsl_r(v116, ne64(v120, cat_w(v123, R([vdupq_n_u32(0); 2]))), v114);
										v129 = v126;
										break 'b23;
									} else {
										v129 = v114;
										break 'b23;
									}
								}
								'b26: {
									v130 = v129;
									v131 = bic_r(v107, v130);
									v132 = any(&v131);
									if v132 {
										v134 = { let c0: R<2> = splat(v93 as u32); i079bc9017f820734(cx, fp.wrapping_add(15360), v131[0], v131[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
										v136 = bsl_r(v131, cne_r(v134, splat(2u32 as u32)), v129);
										v139 = v136;
										break 'b26;
									} else {
										v139 = v129;
										break 'b26;
									}
								}
								'b31: {
									v140 = v139;
									v141 = and_r(v107, v140);
									v142 = bic_r(v107, v141);
									v143 = bic_r(v142, v94);
									v144 = any(&v143);
									if v144 {
										'b33: {
											v146 = { let c0: R<2> = splat(v93 as u32); ia1695dfd350e7a5d(cx, fp.wrapping_add(15360), v143[0], v143[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
											if v144 {
												(v154, v155) = (splat(if false { u32::MAX } else { 0 }), 2u32);
												'l32: loop {
													'b42: {
														v156 = v154;
														v157 = bic_r(v143, v156);
														v158 = any(&v157);
														if v158 {
															'b45: {
																v171 = lda_u64(a1, v157);
																v175 = (320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v155))) as u64);
																v177 = lda_u32(add64(v171, splat64(v175 as u64)), v157);
																v179 = ne64(cat_w(v177, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																v180 = v179;
																v181 = and_r(v157, v180);
																v182 = any(&v181);
																if v182 {
																	v187 = lda_u64(a1, v181);
																	v189 = lda_u32(add64(v187, splat64(v175 as u64)), v181);
																	v192 = bsl_r(v181, eq64(cat_w(v189, R([vdupq_n_u32(0); 2])), v146), v179);
																	v195 = v192;
																	break 'b45;
																} else {
																	v195 = v179;
																	break 'b45;
																}
															}
															v196 = bsl_r(v157, v195, v154);
															v185 = v196;
															break 'b42;
														} else {
															v185 = v154;
															break 'b42;
														}
													}
													if v144 {
														v198 = v155.wrapping_add(1u32);
														if v144 {
															if ((v198 < 6u32)) {
																(v154, v155) = (v185, v198);
																continue 'l32;
															} else {
																v160 = v185;
																break 'b33;
															}
														} else {
															v160 = v185;
															break 'b33;
														}
													} else {
														v160 = v185;
														break 'b33;
													}
												}
											} else {
												v160 = splat(if false { u32::MAX } else { 0 });
												break 'b33;
											}
										}
										v162 = ceq_r(v160, R([vdupq_n_u32(0); 2]));
										v163 = and_r(v143, v162);
										v164 = orr_r(v141, v163);
										v165 = bic_r(v143, v164);
										v166 = bic_r(v165, v94);
										v167 = any(&v166);
										if v167 {
											'b50: {
												v206 = fla((fp as u64).wrapping_add(13568), 8);
												v207 = lda_u64(a1, v166);
												v208 = lda_u64(a1, v166);
												v209 = { let c0: R<2> = splat(v93 as u32); if96168648d74a46c(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v208[0], v208[1], v208[2], v208[3], v24[0], v24[1], v24[2], v24[3], c0[0], c0[1]) };
												v210 = { let c0: R<2> = splat(0u32 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v207[0], v207[1], v207[2], v207[3], v24[0], v24[1], v24[2], v24[3], v209[0], v209[1], c0[0], c0[1], v206[0], v206[1], v206[2], v206[3]) };
												v211 = fla((fp as u64).wrapping_add(13824), 8);
												v212 = lda_u64(a1, v166);
												v213 = lda_u64(a1, v166);
												v214 = { let c0: R<2> = splat(v93 as u32); if96168648d74a46c(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v213[0], v213[1], v213[2], v213[3], v24[0], v24[1], v24[2], v24[3], c0[0], c0[1]) };
												v215 = { let c0: R<2> = splat(1u32 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(27648), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], v212[0], v212[1], v212[2], v212[3], v24[0], v24[1], v24[2], v24[3], v214[0], v214[1], c0[0], c0[1], v211[0], v211[1], v211[2], v211[3]) };
												v216 = ceq_r(v210, splat(1u32 as u32));
												v217 = v216;
												v218 = and_r(v166, v217);
												v219 = any(&v218);
												if v219 {
													'b55: {
														v222 = ld64n((fp as u64).wrapping_add(13824) as u64);
														v223 = ceq_r(v215, splat(4u32 as u32));
														v225 = orr_r(v223, ceq_r(v215, splat(5u32 as u32)));
														v226 = v225;
														v227 = bic_r(v218, v226);
														v228 = any(&v227);
														if v228 {
															'b60: {
																v237 = ceq_r(v215, splat(1u32 as u32));
																v238 = v237;
																v239 = and_r(v227, v238);
																v240 = any(&v239);
																if v240 {
																	v246 = i47cedc5c53922dd8(cx, fp.wrapping_add(27648), v239[0], v239[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v222[0], v222[1], v222[2], v222[3], a3[0], a3[1], a3[2], a3[3]);
																	v247 = bsl_r(v239, v246, v237);
																	v250 = v247;
																	break 'b60;
																} else {
																	v250 = v237;
																	break 'b60;
																}
															}
															v251 = bsl_r(v227, v250, v225);
															v243 = v251;
															break 'b55;
														} else {
															v243 = v225;
															break 'b55;
														}
													}
													v244 = bsl_r(v218, v243, v216);
													v231 = v244;
													break 'b50;
												} else {
													v231 = v216;
													break 'b50;
												}
											}
											'b61: {
												v232 = v231;
												v233 = and_r(v166, v232);
												v234 = bic_r(v166, v232);
												v235 = any(&v233);
												if v235 {
													v253 = ld64n((fp as u64).wrapping_add(13568) as u64);
													v254 = i99f50f546471c7ed(cx, fp.wrapping_add(15360), v233[0], v233[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v253[0], v253[1], v253[2], v253[3], a3[0], a3[1], a3[2], a3[3]);
													v257 = v254;
													break 'b61;
												} else {
													v257 = splat(v13 as u32);
													break 'b61;
												}
											}
											'b66: {
												v258 = bsl_r(v234, splat(4294967295u32 as u32), v257);
												v259 = ceq_r(v258, splat(4294967295u32 as u32));
												v261 = and_r(v259, ceq_r(v215, splat(1u32 as u32)));
												v262 = v261;
												v263 = and_r(v166, v262);
												v264 = any(&v263);
												if v264 {
													'b69: {
														v266 = ld64n((fp as u64).wrapping_add(13568) as u64);
														v267 = ceq_r(v210, splat(4u32 as u32));
														v269 = orr_r(v267, ceq_r(v210, splat(5u32 as u32)));
														v270 = v269;
														v271 = bic_r(v263, v270);
														v272 = any(&v271);
														if v272 {
															'b72: {
																v280 = and_r(v271, v217);
																v281 = any(&v280);
																if v281 {
																	v287 = i47cedc5c53922dd8(cx, fp.wrapping_add(27648), v280[0], v280[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v266[0], v266[1], v266[2], v266[3], a3[0], a3[1], a3[2], a3[3]);
																	v288 = bsl_r(v280, v287, v216);
																	v291 = v288;
																	break 'b72;
																} else {
																	v291 = v216;
																	break 'b72;
																}
															}
															v292 = bsl_r(v271, v291, v269);
															v284 = v292;
															break 'b69;
														} else {
															v284 = v269;
															break 'b69;
														}
													}
													v285 = bsl_r(v263, v284, v261);
													v275 = v285;
													break 'b66;
												} else {
													v275 = v261;
													break 'b66;
												}
											}
											'b73: {
												v276 = v275;
												v277 = and_r(v166, v276);
												v278 = any(&v277);
												if v278 {
													v294 = ld64n((fp as u64).wrapping_add(13824) as u64);
													v295 = i99f50f546471c7ed(cx, fp.wrapping_add(15360), v277[0], v277[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v294[0], v294[1], v294[2], v294[3], a3[0], a3[1], a3[2], a3[3]);
													v296 = bsl_r(v277, v295, v258);
													v299 = v296;
													break 'b73;
												} else {
													v299 = v258;
													break 'b73;
												}
											}
											v301 = cne_r(v299, splat(4294967295u32 as u32));
											v302 = and_r(v166, v301);
											v303 = any(&v302);
											if v303 {
												{ let v = v299; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v315 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v302, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v315 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v306 = bsl_r(v302, splat(v93 as u32), v95);
												v307 = orr_r(v94, v302);
												(v149, v150) = (v307, v306);
												break 'b31;
											} else {
												(v149, v150) = (v94, v95);
												break 'b31;
											}
										} else {
											(v149, v150) = (v94, v95);
											break 'b31;
										}
									} else {
										(v149, v150) = (v94, v95);
										break 'b31;
									}
								}
								v151 = bic_r(v107, v149);
								v152 = any(&v151);
								if v152 {
									v310 = v93.wrapping_add(1u32);
									(v92, v93, v94, v95) = (v151, v310, v149, v150);
									continue 'l15;
								} else {
									(v98, v99) = (v149, v150);
									break 'b20;
								}
							} else {
								(v98, v99) = (v94, v95);
								break 'b20;
							}
						} else {
							(v98, v99) = (v94, v95);
							break 'b20;
						}
					}
					v100 = bic_r(v87, v98);
					v101 = bsl_r(v100, splat(4294967295u32 as u32), v99);
					v77 = v101;
					break 'b11;
				}
			} else {
				v77 = splat(4294967295u32 as u32);
				break 'b11;
			}
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b11;
		}
	}
	return v77;
}

/// `clif_t_hop`, called.
pub(super) unsafe extern "C" fn i6b198edce0723fe2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32_o(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i86e776246f397282(cx, fp.wrapping_add(0), v0[0], v0[1], v9, v13, v18, a3[0], a3[1], a4[0], a4[1]);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

