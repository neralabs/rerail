//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5820e1c47d883adb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v17: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v26: bool;
	let mut v28: u32;
	let mut v31: u32;
	'b3: {
		v0 = k;
		v9 = (a3 != 4294967295u32);
		if v9 {
			v11 = i93d5c070c52119d3(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v12 = (v11 > 1u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = v9;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v17 = a3.wrapping_add(1u32);
			v22 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v23 = (v17 < v22);
			v26 = v23;
			break 'b6;
		} else {
			v26 = v15;
			break 'b6;
		}
	}
	'b9: {
		if v26 {
			v28 = a3.wrapping_add(1u32);
			v31 = v28;
			break 'b9;
		} else {
			v31 = 4294967295u32;
			break 'b9;
		}
	}
	return v31;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58319dbf3d08b281(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v1);
				v21 = lda_u32_o(add64(v18, cat_w(a2, R([vdupq_n_u32(0); 1]))), v1);
				v23 = ceq_r(v21, splat(2u32 as u32));
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v32 = lda_u64(v17, v24);
					v36 = lda_u32_o(add64(v32, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
					v37 = i7e59fc19de6bfb1c(cx, fp.wrapping_add(10752), v24, a0, a1, v36);
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = any(&v25);
			if v41 {
				v43 = lda_u64(v17, v25);
				v47 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v25);
				v48 = cat_w(v47, R([vdupq_n_u32(0); 1]));
				v52 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v25);
				v57 = bsl_w(v25, orr_r(v48, shl64(cat_w(v52, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v40);
				v30 = v57;
				break 'b5;
			} else {
				v30 = v40;
				break 'b5;
			}
		} else {
			v28 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58b43e98d0bf1ac9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i19bcf4884fa705cd(cx, fp.wrapping_add(10752), v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = i8e6c54258fbdf2b2(cx, fp.wrapping_add(10752), v44, a1, v54, a9);
			v56 = i564e5f8161b50048(cx, fp.wrapping_add(10752), v44, a1, a4, a6, a8, a9, a10);
			v57 = ideb69b2c3d61b088(cx, fp.wrapping_add(10752), v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ldg_u32_o(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58da4d66541634c7(cx: Cx) {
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
	i0630e0ddae1d6250(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_xdoc`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58ec91f924f6ac99(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v47: u64;
	let mut v49: i64;
	v1 = k;
	v17 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
	v23 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v34 = (((v17.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v27.wrapping_mul(a1).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = (fp as u64).wrapping_add(10240);
	v36 = (fp as u64).wrapping_add(16128);
	v37 = (fp as u64).wrapping_add(40960);
	idf3351fca6d15d85(cx, fp.wrapping_add(22528), v1, a0, v19, v34, v21, v23, v36.wrapping_sub(v37));
	core::ptr::copy((v36 as u64) as *const u8, (v35 as u64) as *mut u8, 184);
	v47 = (((v19.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v34).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = i7be9e6e1b481ae40(cx, fp.wrapping_add(22528), v1, v25, v35, ((v47 as i64)), v17, a1, a2);
	return v49;
}

/// `blob_find`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5910586145b22127(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v59: R<1>;
	let mut v73: bool;
	let mut v84: bool;
	let mut v75: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v95: R<2>;
	let mut v97: u64;
	let mut v142: u64;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v106: u32;
	let mut v129: R<1>;
	'b3: {
		v4 = k;
		v132 = fla((fp as u64).wrapping_add(0), 4);
		v133 = (fp as u64).wrapping_add(0);
		v134 = a2.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v136 = fla((fp as u64).wrapping_add(0), 4);
		v137 = (fp as u64).wrapping_add(0);
		v138 = a3.wrapping_sub(v137);
		v139 = add64(v136, splat64(v138 as u64));
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = fla((fp as u64).wrapping_add(6400), 384);
		v20 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v21 = (l64(a0)[first(&v4) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = (fp as u64).wrapping_add(38656);
			v28 = (fp as u64).wrapping_add(94208);
			i9cc6d374311d81e8(cx, fp.wrapping_add(75776), v4, a0, a1, v27.wrapping_sub(v28));
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(38656);
			v33 = (fp as u64).wrapping_add(94208);
			ica855d72ba1e090d(cx, fp.wrapping_add(75776), v4, v21, a1, v32.wrapping_sub(v33));
			break 'b3;
		}
	}
	v37 = fla((fp as u64).wrapping_add(38960), 384);
	stj_u32(v4, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
	v39 = fla((fp as u64).wrapping_add(38936), 384);
	stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
	v41 = fla((fp as u64).wrapping_add(38920), 384);
	stj_u64(v4, v20, |j| (((fp as u64).wrapping_add(38920)).wrapping_add(j as u64 * 384)) as *mut u8);
	v43 = fla((fp as u64).wrapping_add(38656), 384);
	v44 = fla((fp as u64).wrapping_add(63488), 4);
	v46 = fla((fp as u64).wrapping_add(18688), 4);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(38656), &v4, 384);
	v49 = id8de6f534f9a2dfd(cx, fp.wrapping_add(32256), v4, v18);
	(v51, v52, v53, v54) = (v4, v49, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v55 = any(&v51);
			if v55 {
				v63 = cne_r(v52, splat(4294967295u32 as u32));
				v64 = and_r(v51, v63);
				v65 = any(&v64);
				if v65 {
					(v70, v71, v72) = (v64, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l10: loop {
						'b15: {
							v73 = any(&v70);
							if v73 {
								'b16: {
									v84 = (v71 < 4u32);
									if v84 {
										v87 = bsl_r(v70, v72, splat(if v84 { u32::MAX } else { 0 }));
										v90 = v87;
										break 'b16;
									} else {
										v90 = splat(if v84 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v91 = v90;
								v92 = and_r(v70, v91);
								v93 = any(&v92);
								if v93 {
									v95 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(32256), v92, a0, a1, v52, splat(v71 as u32));
									v97 = ((v71 as u64)).wrapping_mul(8u64);
									v142 = v97.wrapping_shl(5u64 as u32);
									v99 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v101 = bsl_r(v92, eq64(v95, v99), v72);
									v102 = bic_r(v92, v53);
									v103 = any(&v102);
									if v103 {
										v106 = v71.wrapping_add(1u32);
										(v70, v71, v72) = (v102, v106, v101);
										continue 'l10;
									} else {
										v75 = v101;
										break 'b15;
									}
								} else {
									v75 = v72;
									break 'b15;
								}
							} else {
								v75 = v72;
								break 'b15;
							}
						}
						'b21: {
							v76 = bic_r(v64, v53);
							v78 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
							v79 = and_r(v76, v78);
							v80 = bic_r(v76, v79);
							v81 = bic_r(v80, v53);
							v82 = any(&v81);
							if v82 {
								v109 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(32256), v81, a0, a1, v52, splat(4u32 as u32));
								{ let v = (lo::<1, 2>(v109)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v81, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v112 = add64(v139, splat64(128u64 as u64));
								v113 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(32256), v81, a0, a1, v52, splat(5u32 as u32));
								{ let v = (lo::<1, 2>(v113)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v81, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v116 = add64(v139, splat64(256u64 as u64));
								v117 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(32256), v81, a0, a1, v52, splat(6u32 as u32));
								{ let v = (lo::<1, 2>(v117)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v81, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v120 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v54);
								v121 = orr_r(v53, v81);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v53, v54);
								break 'b21;
							}
						}
						v126 = bic_r(v64, v124);
						v127 = any(&v126);
						if v127 {
							v129 = id8de6f534f9a2dfd(cx, fp.wrapping_add(32256), v126, v18);
							(v51, v52, v53, v54) = (v126, v129, v124, v125);
							continue 'l4;
						} else {
							(v57, v58) = (v124, v125);
							break 'b9;
						}
					}
				} else {
					(v57, v58) = (v53, v54);
					break 'b9;
				}
			} else {
				(v57, v58) = (v53, v54);
				break 'b9;
			}
		}
		v59 = bic_r(v4, v57);
		return bsl_r(v59, splat(if false { u32::MAX } else { 0 }), v58);
	}
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5925967a8d6fae3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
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
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(28160), v2, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i69bb0c54529c180e(cx, fp.wrapping_add(28160), v2, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(31232);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(28160), v2, v21, v18, v22.wrapping_sub(v23));
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = i69bb0c54529c180e(cx, fp.wrapping_add(28160), v2, a0, v28);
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
			v42 = id6b1ccbb350d34ed(cx, fp.wrapping_add(28160), v2, v27, 24u32, v41);
			v43 = (fp as u64).wrapping_add(26112);
			v44 = (fp as u64).wrapping_add(37888);
			icdfed237f59a7203(cx, fp.wrapping_add(28160), v2, v13, v43.wrapping_sub(v44));
			v47 = (((v43 as u64)) as *const u32).read_unaligned();
			v48 = (fp as u64).wrapping_add(26880);
			icdfed237f59a7203(cx, fp.wrapping_add(28160), v2, v13, v48.wrapping_sub(v44));
			v52 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v53 = v47.wrapping_add(v52);
			core::ptr::copy((v22 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v55 = (((v30 as u64)) as *const u64).read_unaligned();
			v57 = (((v55.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v59 = id6b1ccbb350d34ed(cx, fp.wrapping_add(28160), v2, v27, 32u32, v53.wrapping_mul(v57));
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

/// `own_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i592e00e1714ba5d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32(add64(a0, splat64(24u64 as u64)), v1);
			v17 = cne_r(v15, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v17);
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v18);
			v23 = lda_u32_o(add64(v21, splat64(4u64 as u64)), v18);
			v24 = any(&v19);
			if v24 {
				v30 = lda_u64(a0, v19);
				v32 = lda_u32(add64(a0, splat64(16u64 as u64)), v19);
				v37 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v32, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
				v38 = bsl_r(v19, v37, v23);
				v28 = v38;
				break 'b5;
			} else {
				v28 = v23;
				break 'b5;
			}
		} else {
			v26 = iadadb7d63f025492(cx, fp.wrapping_add(0), v1, v8);
			v28 = splat(v26 as u32);
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59384b1e2fae3789(cx: Cx) {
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
	if4645521c7a576d7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i594666e2ed49e151(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `ch_parts_chains`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5992085a121eb5ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v27: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v31: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				v14 = a1.wrapping_add(184u32.wrapping_mul(v11));
				v18 = (((a0.wrapping_add(((v14.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
				v22 = (((a0.wrapping_add(((v14.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
				v24 = v12.wrapping_add(v18.wrapping_add(v22));
				v25 = any(&v0);
				if v25 {
					v31 = v11.wrapping_add(1u32);
					if v25 {
						if ((v31 < a2)) {
							(v11, v12) = (v31, v24);
							continue 'l3;
						} else {
							v27 = v24;
							break 'b4;
						}
					} else {
						v27 = v24;
						break 'b4;
					}
				} else {
					v27 = v24;
					break 'b4;
				}
			}
		} else {
			v27 = 0u32;
			break 'b4;
		}
	}
	return v27;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59b9e0d4e4272981(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v26: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 384);
			v18 = fla((fp as u64).wrapping_add(20480), 384);
			v19 = (fp as u64).wrapping_add(20480);
			v20 = (fp as u64).wrapping_add(65536);
			i494d6f761e93c99b(cx, fp.wrapping_add(33792), v0, a0, v13, 0u32, a1, 1u32, a2, v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v24 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v0, v17);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v35, a0, splat(v13 as u32), v29, splat(2u32 as u32));
							v40 = eq64(v39, a3);
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i5784cd38968006d9(cx, fp.wrapping_add(33792), v42, a0, splat(v13 as u32), v29, splat(3u32 as u32));
								v48 = bsl_r(v42, eq64(v46, splat64(a4 as u64)), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = id8de6f534f9a2dfd(cx, fp.wrapping_add(33792), v35, v17);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `ch_record_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59bcd4f44138ed6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v56: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25) = (v0, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v26 = any(&v22);
					if v26 {
						v34 = clt_r(splat(v23 as u32), a2);
						v35 = and_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v40 = add_r(a1, splat(184u32.wrapping_mul(v23) as u32));
							v44 = lda_u32(add64(a0, cat_w(add_r(v40, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
							v48 = eq64(sx64(v44), a3);
							v49 = and_r(v35, v48);
							v50 = bsl_r(v49, v40, v24);
							v51 = orr_r(v25, v49);
							v52 = bic_r(v35, v51);
							v53 = any(&v52);
							if v53 {
								v56 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25) = (v52, v56, v50, v51);
								continue 'l3;
							} else {
								(v28, v29) = (v51, v50);
								break 'b9;
							}
						} else {
							(v28, v29) = (v25, v24);
							break 'b9;
						}
					} else {
						(v28, v29) = (v25, v24);
						break 'b9;
					}
				}
				v30 = bic_r(v0, v28);
				v31 = bsl_r(v30, splat(4294967295u32 as u32), v29);
				v20 = v31;
				break 'b4;
			}
		} else {
			v18 = i9aa12c62ae277588(cx, fp.wrapping_add(0), v0, v11, a1, a2, a3);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cc112ca5941336(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(({ let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); let mut _o = [0u64; 16]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); } r64(_o) }));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `phase_pscan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59e0bc64e8dc9702(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v26: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v113: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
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
							v54 = lda_u32(add64(v47, cat_w(add_r(v49, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v42);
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
						i2b706c2eb3b712eb(cx, fp.wrapping_add(5632), v35, v58, a2, a3, a4, v59.wrapping_sub(v60));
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
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v23, v79))), R([vdupq_n_u32(0); 1]))), v66, v39);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							v88 = lda_u64(a0, v42);
							v90 = lda_u32(add64(a0, splat64(24u64 as u64)), v42);
							v94 = add64(v88, cat_w(add_r(v90, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1])));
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
			sta_u32_o(add64(v105, cat_w(add_r(v107, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 1]))), v30, v19);
			v113 = lda_u64(a0, v30);
			sta_u32_o(add64(v113, splat64(20u64 as u64)), v30, v26);
			v117 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v118 = (v117 as u32);
			v119 = (words1(v26)[first(&v30) & 15] as u32);
			v120 = i334cc8605cefdb29(cx, fp.wrapping_add(5632), v30, a1, a5, 1u32, v118, v119);
			return ;
		} else {
			return ;
		}
	}
}

/// `po_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59e28c49e6b69709(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = clt_r(a2, splat(64u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = any(&v18);
		if v20 {
			v22 = v14.wrapping_add(1968u32);
			v23 = add_r(splat(v22 as u32), a2);
			v26 = ldg_u8_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v23), 1);
			v27 = v26;
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = bsl_r(v19, splat(255u32 as u32), v30);
		v33 = cne_r(v31, splat(255u32 as u32));
		v34 = and_r(v0, v33);
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = a1.wrapping_add(72u64);
			v39 = i3951d6d15627343c(cx, fp.wrapping_add(12288), v35, a0, a1, a2);
			v40 = i89bdd1403a08895f(cx, fp.wrapping_add(12288), v35, a0, v15, v38, v39);
			v41 = bsl_r(v35, v40, v31);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v31;
			break 'b6;
		}
	}
	return v44;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a49d3432637a501(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: u64;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u64;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v188: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 15] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 15] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 15] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 15] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 15] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = i9cbaea75ecc88bf5(cx, fp.wrapping_add(11776), v1, a1, v64, splat(a11 as u32));
				v66 = i0559aee19a719a5d(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32_o(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v80 = i0438ce75fe76a317(cx, fp.wrapping_add(12800), v69, a1, v65);
					v81 = v80;
					v82 = bic_r(v69, v81);
					v84 = sub_r(v79, bsl_r(v82, splat(0u32 as u32), splat(1u32 as u32)));
					v88 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v89 = i0438ce75fe76a317(cx, fp.wrapping_add(12800), v69, a1, a8);
					v90 = v89;
					v91 = bic_r(v69, v90);
					v95 = bsl_r(v69, ceq_r(v84, sub_r(v88, bsl_r(v91, splat(0u32 as u32), splat(1u32 as u32)))), v67);
					(v98, v99, v100) = (v1, 0u32, v95);
					break 'b6;
				} else {
					(v98, v99, v100) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v101 = any(&v98);
				if v101 {
					v106 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v98);
					v107 = i0438ce75fe76a317(cx, fp.wrapping_add(12800), v98, a1, a8);
					v108 = v107;
					v109 = bic_r(v98, v108);
					v114 = and_r(clt_r(splat(v99 as u32), sub_r(v106, bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))), v100);
					v115 = and_r(v98, v114);
					v116 = any(&v115);
					if v116 {
						'b13: {
							v119 = fla((fp as u64).wrapping_add(21248), 296);
							v120 = (l64(a0)[first(&v115) & 15] as u64);
							v122 = eq64(a0, splat64(v120 as u64));
							v123 = bic_r(v115, v122);
							v124 = (l64(a1)[first(&v115) & 15] as u64);
							v126 = eq64(a1, splat64(v124 as u64));
							v127 = bic_r(v115, v126);
							v128 = orr_r(v123, v127);
							v129 = (l64(a2)[first(&v115) & 15] as u64);
							v131 = eq64(a2, splat64(v129 as u64));
							v132 = bic_r(v115, v131);
							v133 = orr_r(v128, v132);
							v134 = (l64(a3)[first(&v115) & 15] as u64);
							v136 = eq64(a3, splat64(v134 as u64));
							v137 = bic_r(v115, v136);
							v138 = orr_r(v133, v137);
							v139 = (l64(a4)[first(&v115) & 15] as u64);
							v141 = eq64(a4, splat64(v139 as u64));
							v142 = bic_r(v115, v141);
							v143 = orr_r(v138, v142);
							v144 = (l64(a5)[first(&v115) & 15] as u64);
							v146 = eq64(a5, splat64(v144 as u64));
							v147 = bic_r(v115, v146);
							v148 = orr_r(v143, v147);
							v149 = (l64(a6)[first(&v115) & 15] as u64);
							v151 = eq64(a6, splat64(v149 as u64));
							v152 = bic_r(v115, v151);
							v153 = orr_r(v148, v152);
							v154 = any(&v153);
							if v154 {
								v157 = (fp as u64).wrapping_add(21248);
								v158 = (fp as u64).wrapping_add(58880);
								i5f167de1a071cac1(cx, fp.wrapping_add(31232), v115, a0, a1, a2, a3, a4, a5, a6, v157.wrapping_sub(v158));
								break 'b13;
							} else {
								v162 = (fp as u64).wrapping_add(21248);
								v163 = (fp as u64).wrapping_add(58880);
								ie01c505effd3bd5d(cx, fp.wrapping_add(31232), v115, v120, v124, v129, v134, v139, v144, v149, v162.wrapping_sub(v163));
								break 'b13;
							}
						}
						'b16: {
							v169 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v99)));
							v171 = i58319dbf3d08b281(cx, fp.wrapping_add(31232), v115, v119, a7, add_r(a8, splat(v169 as u32)));
							if v154 {
								v173 = (fp as u64).wrapping_add(21248);
								v174 = (fp as u64).wrapping_add(58880);
								i5f167de1a071cac1(cx, fp.wrapping_add(31232), v115, a0, a1, a2, a3, a4, a5, a6, v173.wrapping_sub(v174));
								break 'b16;
							} else {
								v178 = (fp as u64).wrapping_add(21248);
								v179 = (fp as u64).wrapping_add(58880);
								ie01c505effd3bd5d(cx, fp.wrapping_add(31232), v115, v120, v124, v129, v134, v139, v144, v149, v178.wrapping_sub(v179));
								break 'b16;
							}
						}
						v184 = i58319dbf3d08b281(cx, fp.wrapping_add(31232), v115, v119, a10, add_r(v65, splat(v169 as u32)));
						v186 = bsl_r(v115, eq64(v171, v184), v100);
						if v116 {
							v188 = v99.wrapping_add(1u32);
							(v98, v99, v100) = (v115, v188, v186);
							continue 'l6;
						} else {
							v74 = v186;
							break 'b5;
						}
					} else {
						v74 = v100;
						break 'b5;
					}
				} else {
					v74 = v100;
					break 'b5;
				}
			}
		} else {
			v72 = ifb463512acf86a42(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a6b88700656817c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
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

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a7882f587bc341a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i15715ffd5befcfa2(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a9e0fd85c0f3a11(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i05bfab391739c360(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ab6739af6f53482(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v28: R<2>;
	let mut v16: R<2>;
	let mut v43: u64;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i1f2015cd5a109b93(cx, fp.wrapping_add(13824), v1, v9, a1, a2);
			v28 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7424), 4);
				v43 = (fp as u64).wrapping_add(7424);
				v17 = fla((fp as u64).wrapping_add(7680), 1);
				v18 = (fp as u64).wrapping_add(7936);
				v19 = (fp as u64).wrapping_add(30208);
				i1430e4b4a61d4769(cx, fp.wrapping_add(13824), v1, splat64(a0 as u64), a1, v43, v17, v18.wrapping_sub(v19));
				v22 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v23 = v22;
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v30 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v31 = i6e6dd0848c751d41(cx, fp.wrapping_add(13824), v24, a0, v11, v30, a2);
					v34 = v31;
					break 'b6;
				} else {
					v34 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v35 = any(&v25);
			if v35 {
				v37 = fla((fp as u64).wrapping_add(7936), 80);
				v38 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v39 = i005962bb8fe9c4a7(cx, fp.wrapping_add(13824), v25, v37, v38, a2);
				v40 = bsl_w(v25, v39, v34);
				v28 = v40;
				break 'b3;
			} else {
				v28 = v34;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac755aa08585b7b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7b92ff6553a222e7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i2024a387ac57fa0b(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ae41fc37a019814(cx: Cx) {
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
	ibd77db7de8b4e596(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ae5c5adc90be071(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> bool {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: u32;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		id3f6bffe8c51d08e(cx, fp.wrapping_add(8704), v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		id3f6bffe8c51d08e(cx, fp.wrapping_add(8704), v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v102 = true;
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = ib208e13107e6d2bf(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			if ((v99 == 4294967295u32)) {
				v102 = false;
				break 'b3;
			} else {
				id3f6bffe8c51d08e(cx, fp.wrapping_add(8704), v2, a0, v88, v99, v95, 8u32);
				i8ea59e741adc741f(cx, fp.wrapping_add(8704), v2, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v102 = true;
					break 'b3;
				} else {
					id3f6bffe8c51d08e(cx, fp.wrapping_add(8704), v2, a0, v90, v99.wrapping_add(8u32.wrapping_mul(v95)), v96, 8u32);
					i8ea59e741adc741f(cx, fp.wrapping_add(8704), v2, a1, a2, v96, 1u32, a4, a5, a6, a7);
					v102 = true;
					break 'b3;
				}
			}
		}
	}
	return v102;
}

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aef1f95e4729b09(cx: Cx) {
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
	ia2dc9b5b615f10be(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aeff589300428dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = ib4984ff8837aa82b(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i137cc54b42971219(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b070fb27cd46e02(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v11: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: u64;
	let mut v75: u64;
	let mut v88: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v134: u64;
	let mut v135: u32;
	let mut v140: R<1>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v158: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v175: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7680);
	v58 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v11, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7680), 176);
	v62 = (l64(v61)[first(&v11) & 15] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v65 = cne_r(a27, splat(0u32 as u32));
	v66 = and_r(v11, v65);
	v67 = bic_r(v11, v66);
	v68 = any(&v67);
	if v68 {
		'b7: {
			if ((v50 == 0u32)) {
				v73 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v57 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
				v75 = i87057725da760e23(cx, fp.wrapping_add(27136), v67, v73);
				if ((v75 != 0u64)) {
					(((v75.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v75.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v75.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v68 {
				if ((0u32 < v52)) {
					v88 = 0u32;
					'l13: loop {
						'b18: {
							v94 = ((v88.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v95 = a4.wrapping_add(v94);
							v96 = a5.wrapping_add(v94);
							v101 = (((v95.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								'b19: {
									v112 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v113 = (v112 != 0u32);
									if v113 {
										v127 = splat(if v113 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v67, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v129 = bsl_r(v67, ceq_r(v127, R([vdupq_n_u32(0); 1])), splat(if v102 { u32::MAX } else { 0 }));
								v116 = v129;
								break 'b18;
							} else {
								v116 = splat(if v102 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v117 = v116;
							v118 = and_r(v67, v117);
							v119 = any(&v118);
							if v119 {
								v134 = v95.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v135 = (((v134 as u64)) as *const u32).read_unaligned();
								(((v134 as u64)) as *mut u32).write_unaligned(v135.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v140 = bic_r(v67, v117);
							if v119 {
								v145 = a1.wrapping_add((((v88.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v148 = a2.wrapping_add(((v88.wrapping_mul(v56) as u64)));
								v149 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v57 as u64) as *const u8, (v149 as u64) as *mut u8, 176);
								v152 = (((v148.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v152 != 0u64)) {
									v162 = (((v145.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v163 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v118, v149, v162);
									v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v156 = v165;
									break 'b27;
								} else {
									if v119 {
										v169 = (((v145.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v170 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v118, v149, v169);
										v172 = (((v170.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
										v156 = v172;
										break 'b27;
									} else {
										v156 = v49;
										break 'b27;
									}
								}
							} else {
								v156 = v49;
								break 'b27;
							}
						}
						v158 = (words1(bsl_r(v140, splat(0u32 as u32), splat(v156 as u32)))[first(&v67) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v67, v95, v158);
						if v68 {
							v175 = v88.wrapping_add(1u32);
							if v68 {
								if ((v175 < v52)) {
									v88 = v175;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v67);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b1fe8b85538b3ad(cx: Cx) {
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
	i860d320ee1967809(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b685e4f71e4a228(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v16);
			v27 = i6514df60bbd44411(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b7e25f3344996a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = iab8b2e0983fe5c8b(cx, fp.wrapping_add(3072), v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b87fcad9d816009(cx: Cx) {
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
	iff70e673e7814711(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ba509f5b98a8d1c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: i64;
	let mut v48: i64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: i64;
	let mut v71: u32;
	let mut v73: i64;
	let mut v83: i64;
	let mut v92: u32;
	let mut v93: i64;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = ia111c7e5c54e48b9(cx, fp.wrapping_add(13312), v0, a0, v22.wrapping_add(a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v57 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
				v58 = v57.checked_rem(v34).unwrap_or(0);
				v59 = i594666e2ed49e151(cx, fp.wrapping_add(13312), v0, v36, v26);
				v60 = ia111c7e5c54e48b9(cx, fp.wrapping_add(13312), v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v71 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v71.checked_rem(v34).unwrap_or(0) as i64);
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v83 = (((v28.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v26.wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v48 = v83;
						break 'b3;
					} else {
						v92 = (((v28.wrapping_add(((v40.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(v34.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v93 = (v92 as i64);
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bdd78d0de9940cf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v22: u64;
	let mut v28: R<2>;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i378be8cc976de694(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = ibccc90ca85e88690(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c01f1c307258013(cx: Cx) {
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
	i810b72806b9176e9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c0ab436013d0246(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i4a2f4ab3f89ac08c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c330161c692ba26(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i64940b00417d4640(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c351b337da47a6e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v37: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v38: u32;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(15));
		v10 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-4)) }]);
		v11 = a2.checked_div(16u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(v16 as u32), v10, v19); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v33.0[r], v43.0[r]) }]);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(16u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words1(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

