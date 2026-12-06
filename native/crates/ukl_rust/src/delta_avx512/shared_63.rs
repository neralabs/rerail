//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id53a86b9086af9d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v65: u32;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v19 = lda_u32(add64(a1, cat_w(add_r(v15, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v20 = add_r(v15, splat(8u32 as u32));
		v24 = lda_u8(add64(a1, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v26 = i5f312fbebc089f70(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(splat(v39 as u32), v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v57 = lda_u8(add64(a1, cat_w(add_r(v20, splat(v39 as u32)), R([vdupq_n_u32(0); 1]))), v50);
							v59 = i5f312fbebc089f70(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a3, v57);
							v61 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v65 = v39.wrapping_add(1u32);
								(v38, v39, v40) = (v50, v65, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v34);
	return v36;
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id56936874f140b8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `rx_group_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5db50b9e03ba3bd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v56: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v8 = fla((cx.fp as u64).wrapping_add(1536), 64);
	v9 = fla((cx.fp as u64).wrapping_add(8960), 40);
	cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 40), l64(a1), &v0, 24);
	v11 = fla((cx.fp as u64).wrapping_add(8984), 40);
	v13 = lda_u32(add64(a1, splat64(8u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v13, |j| (((cx.fp as u64).wrapping_add(8984)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(8988), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8988)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8992), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8992)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8996), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8996)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(10240), 40);
	cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(8960), &v0, 40);
	v23 = fla((cx.fp as u64).wrapping_add(3584), 40);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(10240), &v0, 40);
	cpy(at((cx.fp as u64).wrapping_add(1536), iota(0), 64), at((cx.fp as u64).wrapping_add(3584), iota(0), 40), &v0, 40);
	v26 = fla((cx.fp as u64).wrapping_add(1576), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1576)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(1580), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1580)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(1584), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1584)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(1588), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1588)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(1596), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(1596)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1592), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1592)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(4864), 40);
	cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 40), l64(a0), &v0, 24);
	v41 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64).wrapping_add(8984)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8988)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8992)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8996)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(8960), &v0, 40);
	v47 = fla((cx.fp as u64).wrapping_add(6144), 40);
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(10240), &v0, 40);
	cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(6144), &v0, 40);
	v50 = ib05233b776792c57(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, v38);
	(v52, v53) = (v0, v50);
	'l1: loop {
		'b6: {
			v54 = any(&v52);
			if v54 {
				v59 = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v53.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v60 = and_r(v52, v59);
				v61 = any(&v60);
				if v61 {
					iacdc4f0c5c76175d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, v8, v53, a1);
					if v61 {
						v68 = ib05233b776792c57(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, v38);
						(v52, v53) = (v60, v68);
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
		v56 = ld_u32(((cx.fp as u64).wrapping_add(1588)) as *const u8, iota(0), 64);
		return v56;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5e732c64a8b9c4a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i1794b5914ca40e6b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `phase_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5f9ea7b825f604c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: i64;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((cx.fp as u64).wrapping_add(3584), 288);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v37); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32(add64(v25, v35), v44);
				v84 = lda_u32(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = i5f312fbebc089f70(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i33bf7f0ff1a0f57a(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i85a3186625a11214(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i85a3186625a11214(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 1]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `state_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6308c2851465819(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(37120), 368);
	v8 = fla((cx.fp as u64).wrapping_add(48896), 368);
	ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
	v10 = fla((cx.fp as u64).wrapping_add(90624), 368);
	cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
	v13 = fla((cx.fp as u64).wrapping_add(37424), 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(37400), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(37384), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(60928), 368);
	cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v25 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v6);
	return v25;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id641f8dc0b267828(cx: Cx) {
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
	ie3faa508192b0e9e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6605c9cd8dcadf2(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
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
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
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
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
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

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id66c90c5c517e411(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v54: bool;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v65: bool;
	let mut v57: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v63: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u32;
	let mut v71: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v95: bool;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v93: bool;
	'b3: {
		v6 = k;
		v17 = (cx.fp as u64).wrapping_add(7424);
		v18 = (cx.fp as u64).wrapping_add(14336);
		iad23a0119a22a972(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, true);
		v20 = (cx.fp as u64).wrapping_add(60416);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		v24 = (((v18.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v25 = (cx.fp as u64).wrapping_add(21248);
		v26 = a1.wrapping_add(4u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v28, v24);
		v31 = (cx.fp as u64).wrapping_add(43520);
		core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		core::ptr::copy((v29 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v35 = (((v29.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v36 = (((v26 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, v36);
		v38 = (cx.fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
		v40 = (((v38 as u64)) as *const u64).read_unaligned();
		v42 = (((v40.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 0u32)) {
			v54 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v47 = (((v38 as u64)) as *const u64).read_unaligned();
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v50 = v35.wrapping_add(24u64);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				if ((v51 >= v49)) {
					v65 = false;
					break 'b6;
				} else {
					v57 = 16u32.wrapping_mul(v51);
					(((v50 as u64)) as *mut u32).write_unaligned(v57);
					v59 = v35.wrapping_add(28u64);
					v60 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v59 as u64)) as *mut u32).write_unaligned(((v60 ^ 1u32)));
					v63 = (v57 < v49);
					v65 = v63;
					break 'b6;
				}
			}
			'b9: {
				v66 = (cx.fp as u64).wrapping_add(26112);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v17);
				v68 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 216);
				v70 = (((v66 as u64)) as *const u32).read_unaligned();
				v71 = (cx.fp as u64).wrapping_add(33024);
				i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v17);
				core::ptr::copy((v68 as u64) as *const u8, (v71 as u64) as *mut u8, 216);
				v75 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v76 = v70.wrapping_add(v75);
				core::ptr::copy((v25 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
				v78 = (((v38 as u64)) as *const u64).read_unaligned();
				v80 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v81 = v76.wrapping_mul(v80);
				v82 = v35.wrapping_add(32u64);
				v83 = (((v82 as u64)) as *const u32).read_unaligned();
				if ((v83 >= v81)) {
					v95 = false;
					break 'b9;
				} else {
					v87 = 16u32.wrapping_mul(v83);
					(((v82 as u64)) as *mut u32).write_unaligned(v87);
					v89 = v35.wrapping_add(36u64);
					v90 = (((v89 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(((v90 ^ 1u32)));
					v93 = (v87 < v81);
					v95 = v93;
					break 'b9;
				}
			}
			if v65 {
				v54 = v65;
				break 'b3;
			} else {
				v54 = v95;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id680bc8d7518201a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v14 = a0.wrapping_add(8u64);
	v15 = (((v14 as u64)) as *const u64).read_unaligned();
	v16 = a0.wrapping_add(40u64);
	v17 = (((v14 as u64)) as *const u64).read_unaligned();
	v18 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
	(v20, v21, v22, v23) = (v0, v18, splat(v11 as u32), v4);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = cne_r(v21, splat(4294967295u32 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					v38 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v39 = (((v14 as u64)) as *const u64).read_unaligned();
					v40 = (((v14 as u64)) as *const u64).read_unaligned();
					v41 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v33, v39, v16, v40, v21);
					v43 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v41));
					v46 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v33, v43), 1);
					v51 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v46, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v52 = and_r(v33, v51);
					v53 = bsl_r(v52, v21, v22);
					v54 = orr_r(v23, v52);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v59 = (((v14 as u64)) as *const u64).read_unaligned();
						v60 = (((v14 as u64)) as *const u64).read_unaligned();
						v61 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v59, v16, v60, v21);
						v62 = (((v14 as u64)) as *const u64).read_unaligned();
						v63 = (((v14 as u64)) as *const u64).read_unaligned();
						v64 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v62, v16, v63, a1);
						v66 = clt_r(v61, v64);
						v67 = bic_r(v55, v66);
						v68 = bsl_r(v67, splat(4294967295u32 as u32), v61);
						(v20, v21, v22, v23) = (v55, v68, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v0, v26);
		return bsl_r(v28, splat(4294967295u32 as u32), v27);
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id696df717fab9d4d(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v17, v46);
								v63 = fla((cx.fp as u64).wrapping_add(39168), 80);
								i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v62);
								v65 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v58, 80);
								v67 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, v63, v46, splat(2u32 as u32));
								v68 = eq64(v67, a3);
								v69 = v68;
								v70 = and_r(v58, v69);
								v71 = any(&v70);
								if v71 {
									v74 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v17, v46);
									i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v70, 80);
									v77 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, v63, v46, splat(3u32 as u32));
									v79 = bsl_r(v70, eq64(v77, a4), v68);
									v82 = v79;
									break 'b12;
								} else {
									v82 = v68;
									break 'b12;
								}
							}
							'b15: {
								v83 = v82;
								v84 = and_r(v58, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v17, v46);
									i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v63, v46, splat(4u32 as u32));
									v92 = bsl_r(v84, eq64(v90, splat64(a5 as u64)), v82);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v82;
									break 'b15;
								}
							}
							'b18: {
								v96 = v95;
								v97 = and_r(v58, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v17, v46);
									i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v100);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v97, 80);
									v103 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, v63, v46, splat(5u32 as u32));
									v105 = bsl_r(v97, (lo::<1, 2>(v103)), v47);
									v106 = orr_r(v48, v97);
									(v109, v110) = (v106, v105);
									break 'b18;
								} else {
									(v109, v110) = (v48, v47);
									break 'b18;
								}
							}
							v111 = bic_r(v58, v109);
							v112 = any(&v111);
							if v112 {
								v114 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v111, v21);
								(v45, v46, v47, v48) = (v111, v114, v110, v109);
								continue 'l4;
							} else {
								(v51, v52) = (v109, v110);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a02308df69e5fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v162: u32;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v202: u32;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v278: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v335: u64;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<1>;
	let mut v309: u32;
	let mut v315: u64;
	let mut v320: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v322: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = splat(if ((v145 < v137)) { u32::MAX } else { 0 });
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b25: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v169 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v162.wrapping_mul(v145).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = splat(if ((v169.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										if v179 {
											v190 = bsl_r(v175, add_r(v146, splat(((v169 & 268435455u32)) as u32)), v146);
											(v182, v183, v184) = (v190, v147, v148);
											break 'b25;
										} else {
											v194 = bsl_r(v175, add_r(v147, splat(((v169 & 268435455u32)) as u32)), v147);
											v196 = bsl_r(v175, add_r(v148, splat(1u32 as u32)), v148);
											(v182, v183, v184) = (v146, v194, v196);
											break 'b25;
										}
									} else {
										(v182, v183, v184) = (v146, v147, v148);
										break 'b25;
									}
								}
								v185 = bic_r(v157, v125);
								v186 = any(&v185);
								if v186 {
									v198 = v145.wrapping_add(1u32);
									(v144, v145, v146, v147, v148) = (v185, v198, v182, v183, v184);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b30: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b30;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b30;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v140);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
						v225 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v127 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v152))), R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
								v235 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v127 {
										v242 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v242);
										idfc0eb2d7990f518(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v243, v137, v141, 2u32);
										v246 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v248);
										v251 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v251);
										(v255, v256, v257, v258) = (v126, 0u32, splat(v218 as u32), splat(v213 as u32));
										'l39: loop {
											'b44: {
												v259 = any(&v255);
												if v259 {
													v265 = splat(if ((v256 < v137)) { u32::MAX } else { 0 });
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b51: {
															v270 = v135.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v278 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v271.wrapping_mul(v256).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v281 = splat(if ((v278.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v125);
															v285 = any(&v284);
															if v285 {
																v288 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v132, v135, v256, v141);
																if v288 {
																	v296 = (((v270 as u64)) as *const u32).read_unaligned();
																	v302 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v302 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v257))[last(&v284)] as u32));
																	v307 = bsl_r(v284, add_r(v257, splat(((v278 & 268435455u32)) as u32)), v257);
																	(v291, v292) = (v307, v258);
																	break 'b51;
																} else {
																	v309 = (((v270 as u64)) as *const u32).read_unaligned();
																	v315 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v309.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v315 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v258))[last(&v284)] as u32));
																	v320 = bsl_r(v284, add_r(v258, splat(((v278 & 268435455u32)) as u32)), v258);
																	(v291, v292) = (v257, v320);
																	break 'b51;
																}
															} else {
																(v291, v292) = (v257, v258);
																break 'b51;
															}
														}
														v293 = bic_r(v266, v125);
														v294 = any(&v293);
														if v294 {
															v322 = v256.wrapping_add(1u32);
															(v255, v256, v257, v258) = (v293, v322, v291, v292);
															continue 'l39;
														} else {
															(v261, v262) = (v292, v291);
															break 'b44;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b44;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b44;
												}
											}
											if v127 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v126)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v262)[last(&v126)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v333 = v252.wrapping_add(336u64);
												v334 = cat_w(v153, R([vdupq_n_u32(0); 1]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v126)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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

/// `merge_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6b11eef4ddfd34b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i2b407ccc67e1678b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6b41c08371c1d7f(cx: Cx) {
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
	i245f4c351aee8206(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6ebd3c1c73f215f(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i34c85e433d2cfd63(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = idfe5ba2d9178d69a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i34c85e433d2cfd63(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = idfe5ba2d9178d69a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					} else {
						break 'b27;
					}
				} else {
					break 'b27;
				}
			}
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id71bf637ff8772eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id71c60734284d982(cx: Cx) {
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
	id8683046e93736e4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id798a69e90bbb9a9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i859a99323afa6342(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = id27e37affe05d9b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7a9121826718ec8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = id56936874f140b8d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ec0c6f9a9b66bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: u32;
	let mut v188: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29696)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v118 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v119 = i0cf9b7c8ffece32a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(30208), 152);
				zrob((cx.fp as u64).wrapping_add(30208), &v103, 152);
				zro(at((cx.fp as u64).wrapping_add(30208), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(30244), 152);
				zro(at((cx.fp as u64).wrapping_add(30244), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30244)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(30280), 152);
				zro(at((cx.fp as u64).wrapping_add(30280), iota(0), 152), &v103, 72);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(30280)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(30352), 152);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(30352)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(30356), 152);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30356)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = i14bea2eed745fd3d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(37376);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
						v158 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64).wrapping_add(30208).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words1(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
									continue 'l13;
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
			}
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v188 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id80701df7efa9c3b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = iaf34ccee585ad8b8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i81512ac59792c70b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8683046e93736e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v111: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v5, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v5, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v5, v100);
		v102 = bic_r(v5, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v115 = fla((cx.fp as u64).wrapping_add(26880), 216);
				ia4a9fecaf9073612(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v69, v72, true);
				v117 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(104448), &v102, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v102, 216);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v122 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v123 = v69.wrapping_add(4u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v124);
				v126 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v125, v121);
				v128 = fla((cx.fp as u64).wrapping_add(87552), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87552), &v102, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v102, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v134 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v137 = (((v123 as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v137);
				v139 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v141 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v141);
				v143 = fla((cx.fp as u64).wrapping_add(84480), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v102);
				v148 = fla((cx.fp as u64).wrapping_add(41472), 104);
				ifce23d0a78fa5d15(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, splat64(v142 as u64), v114, v147);
				v150 = fla((cx.fp as u64).wrapping_add(110592), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110592), &v102, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v102, 104);
				v154 = ld_u64(((cx.fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v156 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v158 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v160 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v162 = lda_u32(add64(v160, splat64(0u64 as u64)), v102);
				v164 = lda_u32(add64(v132, splat64(24u64 as u64)), v102);
				v166 = clt_r(v164, v162);
				v167 = bic_r(v102, v166);
				v168 = bsl_r(v167, splat(0u32 as u32), v162);
				v170 = clt_r(v83, v168);
				v171 = and_r(v102, v170);
				v172 = bic_r(v102, v170);
				v173 = any(&v171);
				if v173 {
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v171, 64);
					v177 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v178 = fla((cx.fp as u64).wrapping_add(84504), 64);
					v179 = ld_u32(((cx.fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(84524), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(87040), 16);
					{ let i = words1(iota(0)); stj_u64(v171, v177, |j| (((cx.fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v171, v179, |j| (((cx.fp as u64).wrapping_add(87040).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v171, v181, |j| (((cx.fp as u64).wrapping_add(87040).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v189 = fla((cx.fp as u64).wrapping_add(45056), 16);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(87040), &v171, 16);
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v171, 64);
					v192 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v171);
					v195 = (((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v171) as u64 * 64)) as *const u32).read_unaligned();
					ie7286d6eef6a0e96(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v171, v189, v132, 24u32, v132, v195, v136, v194, v83);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v199 = any(&v172);
			if v199 {
				v201 = fla((cx.fp as u64).wrapping_add(54784), 480);
				i43a4d2eb4e574114(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v114, splat64(v138 as u64));
				v203 = fla((cx.fp as u64).wrapping_add(121856), 480);
				cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(121856), &v172, 480);
				v205 = fla((cx.fp as u64).wrapping_add(45568), 288);
				i86775b1721c6df19(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v139, v201, splat64(v138 as u64));
				v207 = fla((cx.fp as u64).wrapping_add(112640), 288);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(112640), &v172, 288);
				v209 = fla((cx.fp as u64).wrapping_add(70144), 216);
				id15639531d294f56(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v114);
				v211 = fla((cx.fp as u64).wrapping_add(100352), 216);
				cpyb((cx.fp as u64).wrapping_add(70144), (cx.fp as u64).wrapping_add(100352), &v172, 216);
				v213 = ld_u32(((cx.fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
				v214 = fla((cx.fp as u64).wrapping_add(77056), 216);
				id15639531d294f56(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v114);
				cpyb((cx.fp as u64).wrapping_add(77056), (cx.fp as u64).wrapping_add(100352), &v172, 216);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v219 = add_r(v213, v218);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v172, 64);
				v221 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v223 = lda_u32(add64(v221, splat64(4u64 as u64)), v172);
				v224 = mul_r(v219, v223);
				id499516616f5da29(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v205, v132, 32u32, v154, v156, v158, v224, sub_r(v83, v168));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id87a5f2882d2581a(cx: Cx) {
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
	i1f68de59bb46ecf3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id88e83275b74884d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v22: R<1>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v12 = ib496145f670a4bb8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a1, a2);
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words1(iota(0)); stj_u64(v27, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v33 = i4984335b1d5e0c67(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v27, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((cx.fp as u64).wrapping_add(9984) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id89d31266a2c5596(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibb39d3ac544f20db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib97ba95dbaf8eb94(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_join_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8ba15cd4f1ac2e0(cx: Cx) {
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
	i39c2edef11a916a3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8ca72e419d7ed03(cx: Cx) {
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
	icd872dea3749ca2b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8d5d38d422e239e(cx: Cx) {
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
	i34afb3b81545d351(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

