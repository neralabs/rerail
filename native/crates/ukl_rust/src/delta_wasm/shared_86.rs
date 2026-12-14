//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wn_heap`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if4f878e25bcbb875(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v2 = k;
	v10 = fla((fp as u64).wrapping_add(768), 8);
	v12 = (((a0.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	v13 = 384u32.wrapping_add(v12);
	v14 = add_r(a1, splat(8u32 as u32));
	v16 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	v17 = 8u32.wrapping_mul(v16);
	v19 = add_r(add_r(v14, splat(v17 as u32)), splat(12u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	stj_u32(v2, add_r(splat(v13 as u32), v22), |j| (((fp as u64).wrapping_add(768)).wrapping_add(j as u64 * 8)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(772), 8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(772)).wrapping_add(j as u64 * 8)) as *mut u8);
	v27 = fla((fp as u64).wrapping_add(1024), 8);
	cpyb((fp as u64).wrapping_add(1024).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(768), &v2, 8);
	return ;
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5093a4725107ff3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v43: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v41: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		i05a0a2b81072f040(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(29184);
		i19f34fa7df511e7d(cx, fp.wrapping_add(26112), v3, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v43 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v36 = (((v27 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v41 = v38.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if50e5a5a4244a004(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i0346b0773bc655bb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i682388d54603f39d(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `st_windowed`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if513babfa8717c30(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b5: {
		v0 = k;
		v11 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v12 = ceq_r(v11, splat(6u32 as u32));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add_r(a1, splat(12u32 as u32));
				v19 = add64(splat64(a0 as u64), cat_w(v17, R([vdupq_n_u32(0); 2])));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v17), 1);
				v23 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v20, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v24 = v23;
				v25 = bic_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v17), 1);
					v35 = bsl_r(v25, ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v31, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(4u32 as u32)), v23);
					v38 = v35;
					break 'b6;
				} else {
					v38 = v23;
					break 'b6;
				}
			}
			v39 = bsl_r(v14, v38, v12);
			v29 = v39;
			break 'b5;
		} else {
			v29 = v12;
			break 'b5;
		}
	}
	return v29;
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if51f6bcb4a72cce8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if552d30d1b88e13d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>, a4: u64) {
	let mut v2: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		if v67 {
			v74 = sub_r(splat(v36 as u32), v72);
			v76 = clt_r(splat(4096u32 as u32), v74);
			v77 = bic_r(v2, v76);
			v78 = bsl_r(v77, v74, splat(4096u32 as u32));
			v81 = v78;
			break 'b12;
		} else {
			v81 = splat(v36 as u32);
			break 'b12;
		}
	}
	v82 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v72.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v88 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), v82), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v89 = fla((fp as u64).wrapping_add(5120), 32);
	v90 = add64(splat64(a4 as u64), v89);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v72, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v81, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v88, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `member_kills`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if56d25e3f41a4587(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8_o(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i11ec734cb462570c(cx, fp.wrapping_add(6144), v22, a0, a1, a3);
					v32 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i1e0b31290aae104a(cx, fp.wrapping_add(6144), v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 2]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i15638186bb82ad67(cx, fp.wrapping_add(0), v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5766045e907ffef(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<4> {
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v22: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v58: u64;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v68: bool;
	let mut v77: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v101: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v132: R<2>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v155: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v162: u32;
	let mut v166: u32;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v236: R<2>;
	let mut v239: u64;
	let mut v246: u64;
	let mut v244: u64;
	let mut v248: R<4>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v22 = 0u64;
		v30 = 4u32.wrapping_mul(a3);
		v36 = (((a1.wrapping_add((((44u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add((((60u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = a4.wrapping_shr(10u32 as u32);
		v44 = v43.wrapping_mul(4u32);
		v45 = ice07057a28c3e1de(cx, fp.wrapping_add(10240), v6, a0, v42, v44, 4u32);
		v46 = (v45 as u32);
		v48 = ice07057a28c3e1de(cx, fp.wrapping_add(10240), v6, a0, v42, v44.wrapping_add(4u32), 4u32);
		v49 = (v48 as u32);
		v54 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v58 = ((v36 as u64)).wrapping_add(8u64);
			if ((v58 > ((v54 as u64)))) {
				(v63, v64, v65, v66, v67) = (v13, 0u64, v6, v46, v49);
				break 'b5;
			} else {
				'b10: {
					v72 = v54.wrapping_sub(v36).wrapping_sub(8u32);
					if ((v49 < v72)) {
						v77 = v49;
						break 'b10;
					} else {
						v77 = v72;
						break 'b10;
					}
				}
				if ((v46 < v77)) {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v77);
					break 'b5;
				} else {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v77, v77);
					break 'b5;
				}
			}
		} else {
			(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v49);
			break 'b5;
		}
	}
	'b13: {
		v68 = any(&v63);
		if v68 {
			'b18: {
				v86 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v89 = (((v86 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v91 = ((v43 as u64)).wrapping_mul(4u64);
				if ((v89 > v91)) {
					'b19: {
						v97 = v89.wrapping_sub(v91);
						if ((4u64 < v97)) {
							v106 = 4u64;
							break 'b19;
						} else {
							v106 = v97;
							break 'b19;
						}
					}
					v107 = (v106 as u32);
					v101 = v107;
					break 'b18;
				} else {
					v101 = 0u32;
					break 'b18;
				}
			}
			if ((v101 == 0u32)) {
				v109 = if any(&v63) { 0u64 } else { v64 };
				v95 = splat64(v109 as u64);
				break 'b13;
			} else {
				if v68 {
					'b26: {
						v112 = (v66 as u64);
						v113 = (v67 as u64);
						v115 = (a4.wrapping_shr(8u32 as u32) & 3u32);
						if ((v115 == 0u32)) {
							v132 = splat(0u32 as u32);
							break 'b26;
						} else {
							v123 = v112.wrapping_add(2u64.wrapping_mul(((v115.wrapping_sub(1u32) as u64))));
							v125 = splat(if ((v123 < v113)) { u32::MAX } else { 0 });
							v126 = bic_r(v63, v125);
							v129 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(10240), v63, a0, splat(v36 as u32), splat((((if any(&v126) { v113 } else { v123 }) as u32)) as u32), 2u32);
							v130 = lo::<2, 4>(v129);
							v132 = v130;
							break 'b26;
						}
					}
					v135 = v112.wrapping_add(2u64.wrapping_mul(((v115 as u64))));
					v137 = splat(if ((v135 < v113)) { u32::MAX } else { 0 });
					v138 = bic_r(v63, v137);
					v141 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(10240), v63, a0, splat(v36 as u32), splat((((if any(&v138) { v113 } else { v135 }) as u32)) as u32), 2u32);
					v142 = lo::<2, 4>(v141);
					v145 = v112.wrapping_add(2u64.wrapping_mul(((v101 as u64))));
					v148 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
					(v150, v151, v152) = (v63, v132, v132);
					'l27: loop {
						'b32: {
							v153 = any(&v150);
							if v153 {
								v193 = clt_r(v151, v142);
								v194 = and_r(v150, v193);
								v195 = any(&v194);
								if v195 {
									v199 = add64(splat64(v145 as u64), cat_w(v151, R([vdupq_n_u32(0); 2])));
									v201 = lt64(v199, splat64(v113 as u64));
									v202 = bic_r(v194, v201);
									v205 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(10240), v194, a0, splat(v36 as u32), (lo::<2, 4>(bsl_w(v202, splat64(v113 as u64), v199))), 8u32);
									v206 = orr_r(v205, splat64(9259542123273814144u64 as u64));
									v209 = sub64(v206, splat64(((v148 & ((!9259542123273814144u64)))) as u64));
									v211 = and_r(mvn_r(v205), splat64(v148 as u64));
									v213 = mvn_r(eor_r(v205, splat64(v148 as u64)));
									v217 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v211, and_r(v213, mvn_r(v209))));
									v218 = sub_r(v142, v151);
									v220 = cge_r(v218, splat(8u32 as u32));
									v221 = bic_r(v194, v220);
									v227 = bsl_w(v221, and_r(v217, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v217);
									v228 = { let w0 = l64(v227); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v231 = bsl_r(v194, add_r(v152, (lo::<2, 4>(v228))), v152);
									v232 = bic_r(v194, v65);
									v233 = any(&v232);
									if v233 {
										v236 = add_r(v151, splat(8u32 as u32));
										(v150, v151, v152) = (v232, v236, v231);
										continue 'l27;
									} else {
										v155 = v231;
										break 'b32;
									}
								} else {
									v155 = v152;
									break 'b32;
								}
							} else {
								v155 = v152;
								break 'b32;
							}
						}
						'b37: {
							v156 = bic_r(v63, v65);
							v157 = bsl_r(v156, v155, v132);
							v162 = (((base_on(&v156, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v166 = (v162.wrapping_shr(((v30.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v170 = v112.wrapping_add(2u64.wrapping_mul(((v101.wrapping_sub(1u32) as u64))));
							v172 = splat(if ((v170 < v113)) { u32::MAX } else { 0 });
							v173 = bic_r(v156, v172);
							v176 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(10240), v156, a0, splat(v36 as u32), splat((((if any(&v173) { v113 } else { v170 }) as u32)) as u32), 2u32);
							v179 = add64(splat64(v145 as u64), cat_w((lo::<2, 4>(v176)), R([vdupq_n_u32(0); 2])));
							v180 = cat_w(v157, R([vdupq_n_u32(0); 2]));
							v183 = add64(v179, mul64(v180, splat64(((v166 as u64)) as u64)));
							v185 = lt64(v183, splat64(v113 as u64));
							v186 = bic_r(v156, v185);
							v189 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(10240), v156, a0, splat(v36 as u32), (lo::<2, 4>(bsl_w(v186, splat64(v113 as u64), v183))), 8u32);
							if ((v166 >= 8u32)) {
								v239 = (!0u64);
								v246 = v239;
								break 'b37;
							} else {
								v244 = 1u64.wrapping_shl(((v166.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
								v246 = v244;
								break 'b37;
							}
						}
						v248 = bsl_w(v156, and_r(v189, splat64(v246 as u64)), splat64(v64 as u64));
						v95 = v248;
						break 'b13;
					}
				} else {
					v95 = splat64(v64 as u64);
					break 'b13;
				}
			}
		} else {
			v95 = splat64(v64 as u64);
			break 'b13;
		}
	}
	return v95;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if591db811590ec89(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i701e2ec88b46cf98(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ord_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5bc16c1213ea05c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v106: u64;
	let mut v111: u32;
	let mut v114: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u64;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = if4efe24dd03617c6(cx, fp.wrapping_add(18944), v2, a0, v23);
	v25 = (fp as u64).wrapping_add(6912);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	icfbae61927599657(cx, fp.wrapping_add(18944), v2, a0, v27, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v25 as u64) as *mut u8, 80);
	v33 = (fp as u64).wrapping_add(7008);
	v34 = (fp as u64).wrapping_add(6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(v35);
	v38 = 0u32;
	'l1: loop {
		'b4: {
			v39 = v25.wrapping_add(80u64);
			v42 = v39.wrapping_add((((v38 as u64)).wrapping_mul(4u64)));
			v43 = (((v34 as u64)) as *const u32).read_unaligned();
			if ((v38 < v43)) {
				v106 = (((v20 as u64)) as *const u64).read_unaligned();
				v111 = (((v106.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32);
				v114 = v111;
				break 'b4;
			} else {
				v114 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v42 as u64)) as *mut u32).write_unaligned(v114);
			v116 = any(&v2);
			if v116 {
				v118 = v38.wrapping_add(1u32);
				if v116 {
					if ((v118 < 4u32)) {
						v38 = v118;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v46 = (fp as u64).wrapping_add(7016);
		v47 = (fp as u64).wrapping_add(6156);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		(((v46 as u64)) as *mut u32).write_unaligned(v48);
		v50 = (fp as u64).wrapping_add(7048);
		v51 = (((v47 as u64)) as *const u32).read_unaligned();
		v52 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v25 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
		v54 = (fp as u64).wrapping_add(19552);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v57 = i9def4b0e8e97708d(cx, fp.wrapping_add(23552), v2, v24, v51, v55, v52.wrapping_add(80u64));
		(((v50 as u64)) as *mut u8).write_unaligned((((v57 != 4294967295u32)) as u8));
		v60 = (fp as u64).wrapping_add(7020);
		v61 = (fp as u64).wrapping_add(6960);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		v63 = (fp as u64).wrapping_add(6956);
		v64 = (((v63 as u64)) as *const u32).read_unaligned();
		(((v60 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v64));
		v67 = (fp as u64).wrapping_add(7024);
		v68 = (((v60 as u64)) as *const u32).read_unaligned();
		(((v67 as u64)) as *mut u32).write_unaligned(v68.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v73 = (fp as u64).wrapping_add(7028);
		v75 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v73 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v75 as u32))));
		v79 = (fp as u64).wrapping_add(7032);
		v80 = (((v73 as u64)) as *const u32).read_unaligned();
		(((v79 as u64)) as *mut u32).write_unaligned(v80.wrapping_add(32u32));
		v83 = (fp as u64).wrapping_add(7036);
		v84 = (((v79 as u64)) as *const u32).read_unaligned();
		v85 = (((v60 as u64)) as *const u32).read_unaligned();
		v87 = 4u32.wrapping_mul(v85).wrapping_add(7u32);
		(((v83 as u64)) as *mut u32).write_unaligned(v84.wrapping_add(((v87 & ((!7u32))))));
		v92 = (fp as u64).wrapping_add(7040);
		v93 = (((v83 as u64)) as *const u32).read_unaligned();
		v94 = (((v67 as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v93.wrapping_add(8u32.wrapping_mul(v94)));
		v98 = (fp as u64).wrapping_add(7044);
		v99 = (((v92 as u64)) as *const u32).read_unaligned();
		(((v98 as u64)) as *mut u32).write_unaligned(v99.wrapping_add(16u32));
		v102 = (fp as u64).wrapping_add(14336);
		v103 = a3.wrapping_add(v102);
		core::ptr::copy((v25 as u64) as *const u8, (v103 as u64) as *mut u8, 144);
		return ;
	}
}

/// `sk_clear_form`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5c2b7657d37f7bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v17: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v28: u8;
	let mut v29: u32;
	let mut v32: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v49: u64;
	let mut v63: bool;
	let mut v56: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: u64;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v17 = (a3 >= a2);
		if v17 {
			v20 = (a3.wrapping_sub(a2) >= 2u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v23 {
			v28 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v29 = (v28 as u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = 4294967295u32;
			break 'b6;
		}
	}
	'b10: {
		if ((v32 == 1u32)) {
			(v39, v40) = (v1, a4);
			'l9: loop {
				v41 = any(&v39);
				if v41 {
					v44 = clt_r(v40, splat(4096u32 as u32));
					v45 = and_r(v39, v44);
					v46 = any(&v45);
					if v46 {
						v49 = a0.wrapping_add(2384u64);
						{ let i = words2(v40); stj_u32(v45, splat(0u32 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v46 {
							v56 = add_r(v40, splat(a5 as u32));
							(v39, v40) = (v45, v56);
							continue 'l9;
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				} else {
					break 'b10;
				}
			}
		} else {
			break 'b10;
		}
	}
	if ((v32 == 3u32)) {
		(v61, v62) = (v1, a4);
		'l17: loop {
			v63 = any(&v61);
			if v63 {
				v66 = clt_r(v62, splat(8192u32 as u32));
				v67 = and_r(v61, v66);
				v68 = any(&v67);
				if v68 {
					v71 = a0.wrapping_add(51536u64);
					{ let i = words2(v62); stj_u32(v67, splat(0u32 as u32), |j| ((0u64.wrapping_add((v71 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v68 {
						v78 = add_r(v62, splat(a5 as u32));
						(v61, v62) = (v67, v78);
						continue 'l17;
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

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5c9a53f3f4247b9(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3ef36bd5dd98ec9b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_pv_head_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5d5ae4525162ac2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: i64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v17 = add64(a2, splat64(28u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v18, splat(0u32 as u32));
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lda_u64(a2, v21);
			v26 = lda_u64(add64(a2, splat64(8u64 as u64)), v21);
			v27 = ((-1i64 as i32) as i64);
			v28 = i3e05cda8b10f8612(cx, fp.wrapping_add(9728), v21, a0, v24, v26, splat64(v27 as u64), splat64(v27 as u64));
			(v31, v32) = (v21, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v36 = lda_u32(v17, v33);
				v38 = ceq_r(v36, splat(1u32 as u32));
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					v46 = lda_u32(add64(a2, splat64(32u64 as u64)), v39);
					v50 = lda_u32_o(add64(a1, cat_w(add_r(v46, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
					v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v50.0[r]); r += 1; } R(_o) };
					v52 = bsl_r(v39, v51, v32);
					v53 = orr_r(v31, v39);
					(v56, v57) = (v53, v52);
					break 'b9;
				} else {
					(v56, v57) = (v31, v32);
					break 'b9;
				}
			}
			v58 = bic_r(v33, v56);
			v59 = any(&v58);
			if v59 {
				'b14: {
					v62 = lda_u32(add64(a2, splat64(52u64 as u64)), v58);
					v64 = ceq_r(v62, splat(1u32 as u32));
					v65 = and_r(v58, v64);
					v66 = any(&v65);
					if v66 {
						v70 = lda_u32(add64(a2, splat64(32u64 as u64)), v65);
						v74 = lda_u32_o(add64(a1, cat_w(add_r(v70, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v65);
						v77 = bsl_r(v65, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v74, splat(16711680u32 as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v57);
						v78 = orr_r(v56, v65);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v56, v57);
						break 'b14;
					}
				}
				v83 = bic_r(v58, v81);
				v84 = any(&v83);
				if v84 {
					v87 = lda_u32(add64(a2, splat64(32u64 as u64)), v83);
					v91 = lda_u32_o(add64(a1, cat_w(add_r(v87, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v93 = bsl_r(v83, add_r(v91, splat(1u32 as u32)), v82);
					v43 = v93;
					break 'b8;
				} else {
					v43 = v82;
					break 'b8;
				}
			} else {
				v43 = v57;
				break 'b8;
			}
		} else {
			v43 = v32;
			break 'b8;
		}
	}
	return v43;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5e79979a6145cd1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((fp as u64).wrapping_add(6400), 384);
				if v10 {
					v18 = (fp as u64).wrapping_add(38144);
					v19 = (fp as u64).wrapping_add(93696);
					id7b50c863012d2a2(cx, fp.wrapping_add(75264), v0, a0, splat(a1 as u32), v18.wrapping_sub(v19));
					break 'b6;
				} else {
					v23 = (fp as u64).wrapping_add(38144);
					v24 = (fp as u64).wrapping_add(93696);
					id46468b534d96366(cx, fp.wrapping_add(75264), v0, v6, a1, v23.wrapping_sub(v24));
					break 'b6;
				}
			}
			v28 = fla((fp as u64).wrapping_add(38448), 384);
			stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 384)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(38424), 384);
			stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 384)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(38408), 384);
			stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 384)) as *mut u8);
			v35 = fla((fp as u64).wrapping_add(38144), 384);
			v36 = fla((fp as u64).wrapping_add(62976), 4);
			v38 = fla((fp as u64).wrapping_add(18688), 4);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(38144), &v0, 384);
			v41 = ib12153af08d061e4(cx, fp.wrapping_add(31744), v0, v12);
			v16 = v41;
			break 'b5;
		} else {
			v14 = if9b895ee42bf5e18(cx, fp.wrapping_add(0), v0, v6, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if603a05870f678c5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v16: R<2>;
	let mut v50: R<2>;
	let mut v60: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<4>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v129: R<2>;
	let mut v126: u32;
	let mut v127: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: u32;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v143: R<2>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v163: bool;
	let mut v165: u32;
	let mut v170: i64;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v233: R<2>;
	let mut v230: u32;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v269: u32;
	let mut v210: u32;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v280: u32;
	let mut v213: u64;
	let mut v246: u32;
	let mut v272: u32;
	let mut v273: u32;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v292: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v322: u32;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: u32;
	let mut v308: u32;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v310: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v357: u64;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v367: bool;
	let mut v371: u32;
	let mut v372: u32;
	let mut v378: u32;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v613: u64;
	let mut v614: u64;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: u64;
	let mut v438: u64;
	let mut v441: u64;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v467: R<2>;
	let mut v468: u32;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v477: u64;
	let mut v478: u64;
	let mut v479: u32;
	let mut v488: u32;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v529: R<2>;
	let mut v532: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v495: u32;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v605: u32;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v545: R<4>;
	let mut v547: u64;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v558: R<2>;
	let mut v562: bool;
	let mut v566: u32;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v579: R<4>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v594: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v60 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(8704);
	v77 = (fp as u64).wrapping_add(46592);
	ifda0216f638d56dc(cx, fp.wrapping_add(29696), v16, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(8704), 176);
	v81 = (l64(v80)[first(&v16) & 7] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = ic2c17aa8155b9af3(cx, fp.wrapping_add(29696), v16, a29);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = ib9bd12cf59c960a7(cx, fp.wrapping_add(29696), v16, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v74) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v103 = a29.wrapping_sub(v87);
			v105 = ceq_r(a30, splat(0u32 as u32));
			v106 = and_r(v16, v105);
			v107 = any(&v106);
			if v107 {
				'b8: {
					v109 = a27.wrapping_add(0u64);
					v114 = (((v101.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v115 = (v103 >= v114);
					if v115 {
						v129 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v126 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v127 = (v126 != 0u32);
							if v127 {
								v142 = splat(if v127 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v138 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v140 = bsl_r(v106, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
								v142 = v140;
								break 'b13;
							}
						}
						v143 = bsl_r(v106, v142, splat(if v115 { u32::MAX } else { 0 }));
						v129 = v143;
						break 'b8;
					}
				}
				v130 = v129;
				v131 = bic_r(v106, v130);
				v133 = (words2(bsl_r(v131, splat(0u32 as u32), splat(1u32 as u32)))[first(&v106) & 7] as u32);
				(((v109 as u64)) as *mut u32).write_unaligned(v133);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = a27.wrapping_add(0u64);
		v120 = (((v119 as u64)) as *const u32).read_unaligned();
		v121 = (v120 != 0u32);
		if v121 {
			return ;
		} else {
			v147 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v148 = if4efe24dd03617c6(cx, fp.wrapping_add(29696), v16, v76, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v150 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v155 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v156 = if4efe24dd03617c6(cx, fp.wrapping_add(29696), v16, v76, v155);
					v158 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v159 = if4efe24dd03617c6(cx, fp.wrapping_add(29696), v16, v76, v158);
					if v107 {
						if v107 {
							v185 = v159.wrapping_add(328u64);
							v186 = (((v185 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v186 as u32)))) {
								v165 = 0u32;
								'l25: loop {
									'b32: {
										v170 = (((v159.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v165)) as u64))) as u64)) as *const i64).read_unaligned();
										v171 = (v170 as u32);
										v172 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v106, 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v175 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v177 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v179 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v181 = (l64(v172)[first(&v106) & 7] as u64);
										v182 = i9def4b0e8e97708d(cx, fp.wrapping_add(31232), v106, v156, v171, 0u32, v181);
										if ((v182 == 4294967295u32)) {
											break 'b32;
										} else {
											if v107 {
												(((v156.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v201 = v156.wrapping_add(((v182.wrapping_add(8u32) as u64)));
												v202 = v156.wrapping_add(376u64);
												v203 = (((v202 as u64)) as *const u64).read_unaligned();
												(((v201 as u64)) as *mut u32).write_unaligned(((v203 as u32)));
												(((v202 as u64)) as *mut u64).write_unaligned(((v182 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v107 {
										v210 = v165.wrapping_add(1u32);
										if v107 {
											v213 = (((v185 as u64)) as *const u64).read_unaligned();
											if ((v210 < ((v213 as u32)))) {
												v165 = v210;
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v163 = any(&v16);
				if v163 {
					'b31: {
						if v163 {
							(v223, v224, v225) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v230 = (((base_on(&v223, (v148.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v224)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v230 == 4294967295u32)) {
										v239 = orr_r(v225, v223);
										v242 = v239;
										break 'b41;
									} else {
										v242 = v225;
										break 'b41;
									}
								}
								v243 = bic_r(v223, v242);
								v244 = any(&v243);
								if v244 {
									v246 = v224.wrapping_add(1u32);
									if v244 {
										if ((v246 < 9u32)) {
											(v223, v224, v225) = (v243, v246, v242);
											continue 'l30;
										} else {
											v233 = v242;
											break 'b31;
										}
									} else {
										v233 = v242;
										break 'b31;
									}
								} else {
									v233 = v242;
									break 'b31;
								}
							}
						} else {
							v233 = v50;
							break 'b31;
						}
					}
					v234 = bic_r(v16, v233);
					v235 = any(&v234);
					if v235 {
						'b50: {
							v254 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v254 as u64) as *mut u8, 176);
							v256 = (((v94 as u64)) as *const u64).read_unaligned();
							v258 = if4efe24dd03617c6(cx, fp.wrapping_add(36352), v234, v254, ((v256 as u32)));
							v260 = (((v258.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v261 = (v260 as u32);
							v266 = (((v148.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
							v269 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v235 {
								if ((0u32 < v261)) {
									(v272, v273) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v274 = add_r(splat(v272 as u32), a30);
											v275 = clt_r(v274, splat(v261 as u32));
											v276 = v275;
											v277 = and_r(v234, v276);
											v278 = any(&v277);
											if v278 {
												v292 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v274), splat(0u32 as u32))));
												v295 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v277, v292), 1);
												v298 = ie947267d333d23cc(cx, fp.wrapping_add(29696), v277, v156, (lo::<2, 4>(v295)));
												v300 = bsl_r(v277, ceq_r(v298, splat(4294967295u32 as u32)), v275);
												v303 = v300;
												break 'b63;
											} else {
												v303 = v275;
												break 'b63;
											}
										}
										v304 = v303;
										v305 = bic_r(v234, v304);
										v307 = i61bcfa55701745d2(cx, fp.wrapping_add(29696), v234, bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v308 = v273.wrapping_add(v307);
										if v235 {
											v310 = v272.wrapping_add(a31);
											if v235 {
												if ((v310 < v261)) {
													(v272, v273) = (v310, v308);
													continue 'l55;
												} else {
													v280 = v308;
													break 'b50;
												}
											} else {
												v280 = v308;
												break 'b50;
											}
										} else {
											v280 = v308;
											break 'b50;
										}
									}
								} else {
									v280 = 0u32;
									break 'b50;
								}
							} else {
								v280 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v281 = and_r(v234, v105);
							v282 = any(&v281);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v280);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v322 = (((v119 as u64)) as *const u32).read_unaligned();
							if v282 {
								v325 = ie7123bfc6196b6a4(cx, fp.wrapping_add(29696), v281, v156, v322);
								v326 = bsl_r(v281, splat(v325 as u32), splat(0u32 as u32));
								v329 = v326;
								break 'b68;
							} else {
								v329 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned((words2(v329)[last(&v281)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v335 = (((v119 as u64)) as *const u32).read_unaligned();
							v337 = i5812c411ed968f42(cx, fp.wrapping_add(29696), v234, v156, v322);
							v339 = (((v156.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v340 = (v339 as u32);
							if ((v340 == 0u32)) {
								v349 = 0u32;
								break 'b78;
							} else {
								v347 = (((v156.wrapping_add(((v340.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v349 = v347;
								break 'b78;
							}
						}
						'b81: {
							if ((v337 != v349)) {
								v353 = 32u32.wrapping_add(4u32.wrapping_mul(v337));
								v356 = v353;
								break 'b81;
							} else {
								v356 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v357 = v156.wrapping_add(352u64);
							v358 = (((v357 as u64)) as *const u64).read_unaligned();
							v359 = 384u64.wrapping_add(v358);
							v361 = v359.wrapping_add(((v356 as u64)));
							v362 = v322.wrapping_sub(v335);
							v363 = (v362 as u64);
							v367 = ide5e70a0c2d208a8(cx, fp.wrapping_add(29696), v234, v102, 13u32, v361.wrapping_add(v363.wrapping_mul(((v269 as u64)))));
							if v367 {
								v371 = 1u32;
								break 'b84;
							} else {
								v371 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v372 = i5a627811962bb6e4(cx, fp.wrapping_add(29696), v234, v371, a30, a31, a27);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v372);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v378 = (((v119 as u64)) as *const u32).read_unaligned();
						if ((v378 == 0u32)) {
							return ;
						} else {
							if v235 {
								'b94: {
									if ((v356 != 0u32)) {
										i781f272b7b0db952(cx, fp.wrapping_add(29696), v234, v156, v337, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v390 = (((v357 as u64)) as *const u64).read_unaligned();
									v392 = 384u32.wrapping_add(((v390 as u32)));
									if v235 {
										if ((0u32 < v261)) {
											(v394, v395, v396) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v397 = add_r(splat(v394 as u32), a30);
													v398 = clt_r(v397, splat(v261 as u32));
													v399 = v398;
													v400 = and_r(v234, v399);
													v401 = any(&v400);
													if v401 {
														v412 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v397), splat(0u32 as u32))));
														v415 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v400, v412), 1);
														v418 = bsl_r(v400, (lo::<2, 4>(v415)), splat(0u32 as u32));
														v419 = ie947267d333d23cc(cx, fp.wrapping_add(29696), v400, v156, v418);
														v420 = bsl_r(v400, v419, splat(4294967295u32 as u32));
														v422 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v397));
														v425 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v400, v422), 1);
														v426 = bsl_r(v400, v425, splat(0u32 as u32));
														(v429, v430, v431) = (v420, v426, v418);
														break 'b107;
													} else {
														(v429, v430, v431) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b110: {
													v434 = and_r(v398, ceq_r(v429, splat(4294967295u32 as u32)));
													v435 = bic_r(v234, v434);
													v436 = bsl_r(v435, splat(0u32 as u32), splat(1u32 as u32));
													v437 = (fp as u64).wrapping_add(26624);
													v438 = (fp as u64).wrapping_add(32768);
													ibbc9a0705ec8ed6d(cx, fp.wrapping_add(29696), v234, v436, a30, a31, a27, v437.wrapping_sub(v438));
													v441 = (fp as u64).wrapping_add(27136);
													ibbc9a0705ec8ed6d(cx, fp.wrapping_add(29696), v234, v430, a30, a31, a27, v441.wrapping_sub(v438));
													v445 = clt_r(v395, splat(v335 as u32));
													v446 = and_r(v234, v445);
													v447 = bic_r(v234, v445);
													v448 = any(&v446);
													if v448 {
														v450 = sub_r(splat(v335 as u32), v395);
														v451 = fla((fp as u64).wrapping_add(26628), 8);
														v452 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v454 = clt_r(v450, v452);
														v455 = bic_r(v446, v454);
														v456 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v457 = bsl_r(v455, v456, v450);
														v460 = v457;
														break 'b110;
													} else {
														v460 = splat(v60 as u32);
														break 'b110;
													}
												}
												'b114: {
													v461 = bsl_r(v447, splat(0u32 as u32), v460);
													if v282 {
														(v467, v468) = (v281, 0u32);
														'l113: loop {
															v469 = any(&v467);
															if v469 {
																v472 = clt_r(splat(v468 as u32), v461);
																v473 = and_r(v467, v472);
																v474 = any(&v473);
																if v474 {
																	v477 = v156.wrapping_add(376u64);
																	v478 = (((v477 as u64)) as *const u64).read_unaligned();
																	v479 = (v478 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v468) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v479);
																	v488 = (((v156.wrapping_add(((v479.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v477 as u64)) as *mut u64).write_unaligned(((v488 as u64)));
																	v491 = bic_r(v473, v233);
																	v492 = any(&v491);
																	if v492 {
																		v495 = v468.wrapping_add(1u32);
																		(v467, v468) = (v491, v495);
																		continue 'l113;
																	} else {
																		break 'b114;
																	}
																} else {
																	break 'b114;
																}
															} else {
																break 'b114;
															}
														}
													} else {
														break 'b114;
													}
												}
												'b123: {
													if v401 {
														'b126: {
															v498 = fla((fp as u64).wrapping_add(26624), 8);
															v499 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v500 = add_r(v395, v499);
															v502 = cne_r(v429, splat(4294967295u32 as u32));
															v503 = bic_r(v400, v502);
															v504 = any(&v503);
															if v504 {
																v516 = clt_r(v500, splat(v335 as u32));
																v517 = and_r(v503, v516);
																v518 = bic_r(v503, v516);
																v519 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v520 = add_r(splat(1u32 as u32), v519);
																v524 = ld_u32(base_on(&v517, 0u64.wrapping_add((a28 as u64))), ix_on(v517, v520), 4);
																v529 = bsl_r(v503, bsl_r(v518, add_r(splat(v392 as u32), mul_r(sub_r(v500, splat(v335 as u32)), splat(v269 as u32))), v524), v429);
																v532 = v529;
																break 'b126;
															} else {
																v532 = v429;
																break 'b126;
															}
														}
														'b134: {
															v533 = fla((fp as u64).wrapping_add(27136), 8);
															v534 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v535 = add_r(v396, v534);
															v536 = add_r(v532, splat(4u32 as u32));
															{ let i = words2(v536); stj_u32(v400, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v401 {
																(v541, v542) = (v400, 0u32);
																'l133: loop {
																	v545 = add64(add64(splat64(v156 as u64), cat_w(v532, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																	v547 = (2u32.wrapping_mul(v542) as u64);
																	{ let i = words2(v532); stj_u16(v541, splat(0u16 as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add(8u64).wrapping_add((v547 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v550 = bic_r(v541, v233);
																	v551 = any(&v550);
																	if v551 {
																		v566 = v542.wrapping_add(1u32);
																		if v551 {
																			if ((v566 < 4u32)) {
																				(v541, v542) = (v550, v566);
																				continue 'l133;
																			} else {
																				break 'b134;
																			}
																		} else {
																			break 'b134;
																		}
																	} else {
																		break 'b134;
																	}
																}
															} else {
																break 'b134;
															}
														}
														'b144: {
															v553 = bic_r(v400, v233);
															v554 = add_r(v532, splat(24u32 as u32));
															{ let i = words2(v554); stj_u32(v553, splat(9u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v558 = add_r(v532, splat(28u32 as u32));
															{ let i = words2(v558); stj_u32(v553, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v562 = any(&v553);
															if v562 {
																v574 = 0u32;
																'l143: loop {
																	v575 = add_r(v532, splat(32u32 as u32));
																	v576 = 4u32.wrapping_mul(v574);
																	v577 = add_r(v575, splat(v576 as u32));
																	v579 = add64(splat64(v156 as u64), cat_w(v577, R([vdupq_n_u32(0); 2])));
																	v581 = i8125906989839209(cx, fp.wrapping_add(29696), v553, v148, v261, v266, add_r(v535, v430), v574);
																	v582 = i8125906989839209(cx, fp.wrapping_add(29696), v553, v148, v261, v266, v535, v574);
																	{ let i = words2(v577); stj_u32(v553, sub_r(v581, v582), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v562 {
																		v594 = v574.wrapping_add(1u32);
																		if v562 {
																			if ((v594 < 9u32)) {
																				v574 = v594;
																				continue 'l143;
																			} else {
																				break 'b144;
																			}
																		} else {
																			break 'b144;
																		}
																	} else {
																		break 'b144;
																	}
																}
															} else {
																break 'b144;
															}
														}
														{ let i = words2(v532); stj_u32(v553, v431, |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v589 = and_r(v553, v434);
														v590 = any(&v589);
														if v590 {
															id9abca0a2f7fc2ca(cx, fp.wrapping_add(29696), v589, v156, v532);
															break 'b123;
														} else {
															break 'b123;
														}
													} else {
														break 'b123;
													}
												}
												v507 = fla((fp as u64).wrapping_add(26628), 8);
												v508 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v509 = add_r(v395, v508);
												v510 = fla((fp as u64).wrapping_add(27140), 8);
												v511 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v512 = add_r(v396, v511);
												if v235 {
													v605 = v394.wrapping_add(a31);
													if v235 {
														if ((v605 < v261)) {
															(v394, v395, v396) = (v605, v509, v512);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v282 {
									v613 = v156.wrapping_add(368u64);
									v614 = (((v613 as u64)) as *const u64).read_unaligned();
									(((v613 as u64)) as *mut u64).write_unaligned(v614.wrapping_add(((v322 as u64))));
									if ((v322 > v335)) {
										(((v357 as u64)) as *mut u64).write_unaligned(((v392.wrapping_add(v362.wrapping_mul(v269)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if65310d699361873(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = i52b24ac39111e824(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `rr_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if699d17704966f51(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64) {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u64;
	let mut v29: u64;
	v1 = k;
	v11 = (fp as u64).wrapping_add(1792);
	(((v11 as u64)) as *mut u64).write_unaligned(a0.wrapping_add(((a1 as u64))));
	v15 = (fp as u64).wrapping_add(1800);
	(((v15 as u64)) as *mut u64).write_unaligned(a2.wrapping_add(((a3 as u64))));
	v19 = (fp as u64).wrapping_add(1808);
	(((v19 as u64)) as *mut u64).write_unaligned(a5);
	v21 = (fp as u64).wrapping_add(1816);
	(((v21 as u64)) as *mut u64).write_unaligned(a6);
	v23 = (fp as u64).wrapping_add(1824);
	(((v23 as u64)) as *mut u64).write_unaligned(0u64);
	v25 = (((v15 as u64)) as *const u64).read_unaligned();
	i6856429e75c943fa(cx, fp.wrapping_add(13824), v1, v25, a4, v11.wrapping_add(40u64));
	v28 = (fp as u64).wrapping_add(7680);
	v29 = a7.wrapping_add(v28);
	core::ptr::copy((v11 as u64) as *const u8, (v29 as u64) as *mut u8, 184);
	return ;
}

/// `phase_encwords`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if69bc5e7f54b8f8b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32_o(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v89 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v90 = and_r(v29, v89);
				v91 = any(&v90);
				if v91 {
					v95 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v96 = lda_u64(v21, v90);
					v97 = lda_u32(v23, v90);
					v98 = add_r(v97, splat(64u32 as u32));
					v104 = lda_u32(add64(v96, cat_w(add_r(add_r(v98, mul_r(v95, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
					v106 = cle_r(v104, a2);
					v107 = and_r(v90, v106);
					v108 = bic_r(v90, v106);
					v109 = bsl_r(v107, v95, v31);
					v110 = bsl_r(v108, v95, v30);
					(v29, v30, v31) = (v90, v110, v109);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32_o(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32_o(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32_o(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32_o(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32_o(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32_o(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v74 = ceq_r(v51, splat(1u32 as u32));
			v75 = bic_r(v2, v74);
			v76 = bsl_r(v75, v56, splat(0u32 as u32));
			v78 = ceq_r(v51, splat(2u32 as u32));
			v79 = bic_r(v2, v78);
			v80 = bsl_r(v79, v61, splat(0u32 as u32));
			v81 = (l64(v21)[first(&v2) & 7] as u64);
			v83 = eq64(v21, splat64(v81 as u64));
			v84 = bic_r(v2, v83);
			v85 = any(&v84);
			if v85 {
				v113 = (fp as u64).wrapping_add(14592);
				v114 = (fp as u64).wrapping_add(23552);
				ibcafb831f09bea5b(cx, fp.wrapping_add(18432), v2, v21, v76, v80, v66, v113.wrapping_sub(v114));
				break 'b9;
			} else {
				v118 = (fp as u64).wrapping_add(14592);
				v119 = (fp as u64).wrapping_add(23552);
				i10101ce69b57fd6b(cx, fp.wrapping_add(18432), v2, v81, v76, v80, v66, v118.wrapping_sub(v119));
				break 'b9;
			}
		}
		'b14: {
			v123 = and_r(v2, v74);
			v124 = any(&v123);
			if v124 {
				v126 = (l64(v21)[first(&v123) & 7] as u64);
				v128 = eq64(v21, splat64(v126 as u64));
				v129 = bic_r(v123, v128);
				v130 = any(&v129);
				if v130 {
					v157 = (fp as u64).wrapping_add(14592);
					v158 = (fp as u64).wrapping_add(23552);
					i5ee483b3fb9ba3df(cx, fp.wrapping_add(18432), v123, v21, v56, v61, v157.wrapping_sub(v158));
					break 'b14;
				} else {
					v162 = (fp as u64).wrapping_add(14592);
					v163 = (fp as u64).wrapping_add(23552);
					i379e8c6fc520fae9(cx, fp.wrapping_add(18432), v123, v126, v56, v61, v162.wrapping_sub(v163));
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v134 = ceq_r(v46, splat(0u32 as u32));
		v135 = bic_r(v2, v134);
		v137 = add_r(v41, bsl_r(v135, splat(56u32 as u32), splat(48u32 as u32)));
		v140 = cat_w(and_r(v137, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v143 = lda_u32_o(add64(a1, cat_w(v137, R([vdupq_n_u32(0); 2]))), v2);
		v147 = lo::<2, 4>(add64(v140, mul64(sx64(v143), splat64((8i64 as i64) as u64))));
		v151 = add64(a1, cat_w(add_r(v147, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v152 = fla((fp as u64).wrapping_add(14592), 32);
		v154 = i53d8147238e60e3f(cx, fp.wrapping_add(18432), v2, a0, a1, v41, v152, v46, bsl_r(v79, splat(0u32 as u32), v61), v72);
		sta_u64_o(v151, v2, v154);
		return ;
	}
}

/// `ch_term`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if6a6229b10f9f75c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words2(v21)[first(&v1) & 7] as u32);
		v23 = i7ae5c1fb12ec8187(cx, fp.wrapping_add(8704), v1, a0, v22, a1, a2);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = i623357a786526f15(cx, fp.wrapping_add(8704), v26, a0, v29, v23, splat(2u32 as u32));
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words2(v40)[first(&v36) & 7] as u32);
				v42 = i7ae5c1fb12ec8187(cx, fp.wrapping_add(8704), v36, a0, v41, a1, a2);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = i623357a786526f15(cx, fp.wrapping_add(8704), v45, a0, v51, v42, splat(2u32 as u32));
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words2(v64)[first(&v60) & 7] as u32);
					v66 = i7ae5c1fb12ec8187(cx, fp.wrapping_add(8704), v60, a0, v65, a1, a2);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = i623357a786526f15(cx, fp.wrapping_add(8704), v69, a0, v73, v66, splat(2u32 as u32));
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words2(v86)[first(&v82) & 7] as u32);
					v88 = i7ae5c1fb12ec8187(cx, fp.wrapping_add(8704), v82, a0, v87, a1, a2);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if725f8289a5cae26(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: i64;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	'b3: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v13 = i9ae9f75258d2bd37(cx, fp.wrapping_add(2560), v4, a0, a2);
		v15 = lda_u32(add64(v13, splat64(4u64 as u64)), v4);
		v17 = ceq_r(v15, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i6692f7205d1e28ec(cx, fp.wrapping_add(2560), v18, v13, splat(a1 as u32));
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v26 = bic_r(v4, v24);
		v27 = any(&v26);
		if v27 {
			v29 = ia7388196fdf7f68b(cx, fp.wrapping_add(2560), v26, a0, 0u32);
			v30 = icaeb6eb900e894ec(cx, fp.wrapping_add(2560), v26, v29, a1);
			v32 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(2560), v26, add64(v13, splat64(8u64 as u64)), splat(a1 as u32));
			v34 = lda_u32(add64(v13, splat64(0u64 as u64)), v26);
			v35 = ceq_r(v34, splat(0u32 as u32));
			v38 = orr_r(v35, cge_r(v34, splat(63u32 as u32)));
			v39 = and_r(v26, v38);
			v41 = bsl_w(v39, add64(v32, splat64(v30 as u64)), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v44 = any(&v43);
			if v44 {
				v50 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(2560), v43, add64(v13, splat64(72u64 as u64)), splat(a1 as u32));
				v51 = cat_w(v34, R([vdupq_n_u32(0); 2]));
				v56 = add64(v50, and_r(splat64(v30 as u64), sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v51), splat(63))), splat64(1u64 as u64))));
				v61 = shlv64(add64(v32, sarv64(splat64(v30 as u64), and_r(lo::<2, 4>(cat_w(v34, R([vdupq_n_u32(0); 2]))), splat(63)))), and_r(lo::<2, 4>(v51), splat(63)));
				v65 = bsl_w(v43, orr_r(v61, v56), v41);
				v47 = v65;
				break 'b8;
			} else {
				v47 = v41;
				break 'b8;
			}
		} else {
			v47 = v25;
			break 'b8;
		}
	}
	return v47;
}

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if74a61cd51a96cfd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64, a5: u64) {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u64;
	v0 = k;
	v15 = 8u32.wrapping_mul(a2);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v0, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v0, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v0, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(6656);
	v59 = (fp as u64).wrapping_add(32256);
	if699d17704966f51(cx, fp.wrapping_add(24576), v0, v23, v29, v37, v43, v49, v57, a3, v58.wrapping_sub(v59));
	v62 = (fp as u64).wrapping_add(6688);
	(((v62 as u64)) as *mut u64).write_unaligned(a4);
	v64 = (fp as u64).wrapping_add(18432);
	v65 = a5.wrapping_add(v64);
	core::ptr::copy((v58 as u64) as *const u8, (v65 as u64) as *mut u8, 184);
	return ;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if762c768416c4528(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = i1f2d8189aa85ee29(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if77396f20ba47af8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if7882998a59e021b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v14: R<4>;
	let mut v21: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
}

