//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2389bf7867e80448(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i276d68b534486f17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i240587541699fb9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words1(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24617b343b78fe69(cx: Cx, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v94: R<2>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla((cx.fp as u64).wrapping_add(1280), 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(8 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v94;
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24940d2abdce6969(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: i32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v63: R<1>;
	let mut v54: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, splat(a4 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		{ let i = words1(v77); stj_u32(v2, splat(a6 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24b9d1c835c8b5d1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = ia5af45c90a0ee775(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24ed63cc0834dddb(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v36: R<1>;
	let mut v74: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v112: R<1>;
	let mut v115: i64;
	let mut v116: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v127: R<2>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v148: u32;
	let mut v144: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v164: R<1>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v22 = false;
	v23 = i1e9eef1402f12717(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, splat(0u32 as u32), v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = add_r(splat(64u32 as u32), mul_r(v29, splat(16u32 as u32)));
					v50 = lda_u32(add64(v24, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v41);
					v55 = lda_u64(add64(v23, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v29)), R([vdupq_n_u32(0); 1]))), v41);
					v58 = lda_u32(add64(v24, cat_w(v46, R([vdupq_n_u32(0); 1]))), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, splat(0u32 as u32), v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(v72, v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, cat_w(add_r(add_r(v46, splat(8u32 as u32)), v72), R([vdupq_n_u32(0); 1]))), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<1, 2>(shrv64(splat64(v99 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v72), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v112 = bsl_r(v107, add_r(v72, splat(1u32 as u32)), v72);
										(v71, v72, v73) = (v107, v112, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 1]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v115 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v116 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v116 > 1u32)) {
										'b27: {
											if v83 {
												v148 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v148)) {
													(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v140 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v139);
														v142 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v138, ((v140 as u64)));
														if v83 {
															v154 = v139.wrapping_add(1u32);
															if v83 {
																v157 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v154 < v157)) {
																	(v138, v139) = (v142, v154);
																	continue 'l28;
																} else {
																	v144 = v142;
																	break 'b27;
																}
															} else {
																v144 = v142;
																break 'b27;
															}
														} else {
															v144 = v142;
															break 'b27;
														}
													}
												} else {
													v144 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v145 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v144, 24301u64);
										v146 = v145;
										v127 = v146;
										break 'b22;
									} else {
										v127 = splat64(v115 as u64);
										break 'b22;
									}
								}
								v128 = lo::<1, 2>(v55);
								v130 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v127);
								v131 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v128, v130);
								v133 = ceq_r(v131, splat(0u32 as u32));
								v134 = and_r(v82, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v31);
								v136 = orr_r(v30, v134);
								(v120, v121) = (v136, v135);
								break 'b19;
							} else {
								(v120, v121) = (v30, v31);
								break 'b19;
							}
						}
						v122 = bic_r(v41, v120);
						v123 = any(&v122);
						if v123 {
							v164 = bsl_r(v122, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v122, v164, v120, v121);
							continue 'l1;
						} else {
							(v34, v35) = (v120, v121);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24f9c0e9f43aaf30(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v66: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v146: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v175: R<1>;
	let mut v160: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v181: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v214: R<1>;
	let mut v218: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v22 = (l64(a0)[first(&v4) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = cat_w(a3, R([vdupq_n_u32(0); 1]));
				v30 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
				v32 = add64(shrv64(v28, and_r(lo::<1, 2>(v30), splat(63))), splat64(1u64 as u64));
				v33 = { let w0 = l64(v32); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v35 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v33)));
				v41 = sub64(v28, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v35, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v30), splat(63))));
				v42 = add_r(a2, v35);
				v43 = (18446744073709551614u64 as u32);
				v44 = add_r(v42, splat(v43 as u32));
				v45 = and_r(v44, splat(63u32 as u32));
				v48 = lo::<1, 2>(shrv64(v41, and_r(lo::<1, 2>(cat_w(v45, R([vdupq_n_u32(0); 1]))), splat(63))));
				v50 = add_r(R(core::array::from_fn(|r| vshlq_u32(v35.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v48);
				v52 = clt_r(v45, splat(32u32 as u32));
				v53 = bic_r(v4, v52);
				v56 = bsl_r(v53, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v44, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v58 = add_r(v56, splat(((18446744073709551615u64 as u32)) as u32));
				v60 = and_r((lo::<1, 2>(v41)), v58);
				v66 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v71 = cne_r(and_r(ne64(and_r(v66, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v72 = and_r(v4, v71);
				v73 = bic_r(v4, v71);
				v74 = any(&v72);
				if v74 {
					v83 = i4b18c9030a1dcb7e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v72, a0, add_r(a1, and_r((lo::<1, 2>(v66)), splat(v43 as u32))), v60);
					v84 = bsl_w(v72, v83, splat64(0u64 as u64));
					v87 = v84;
					break 'b6;
				} else {
					v87 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v88 = any(&v73);
			if v88 {
				'b13: {
					v92 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v73);
					v93 = ia2f634df7ffb922d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, a1, a2, a3);
					v94 = bsl_r(v73, v93, splat(0u32 as u32));
					v98 = cne_r(and_r(ceq_r(v92, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v99 = and_r(v73, v98);
					v100 = bic_r(v73, v98);
					v101 = any(&v99);
					if v101 {
						'b16: {
							v106 = lda_u32(add64(a0, cat_w(v94, R([vdupq_n_u32(0); 1]))), v99);
							v107 = bsl_r(v99, v106, splat(0u32 as u32));
							v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
							v113 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							v114 = bsl_r(v99, v113, splat(0u32 as u32));
							v118 = cne_r(and_r(ceq_r(v114, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v119 = and_r(v99, v118);
							v120 = bic_r(v99, v118);
							v121 = bsl_w(v119, v109, splat64(0u64 as u64));
							v122 = any(&v120);
							if v122 {
								'b19: {
									v136 = cne_r(and_r(ceq_r(v114, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v137 = and_r(v120, v136);
									v138 = bic_r(v120, v136);
									v141 = bsl_w(v137, sx64(v107), splat64(0u64 as u64));
									v142 = any(&v138);
									if v142 {
										'b21: {
											v152 = bsl_r(v138, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v114.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v155 = lda_u32(add64(a0, cat_w(v152, R([vdupq_n_u32(0); 1]))), v138);
											v156 = bsl_r(v138, v155, splat(0u32 as u32));
											if v142 {
												(v162, v163, v164, v165, v166) = (v138, splat(0u32 as u32), v156, splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v170 = cne_r(and_r(clt_r(v163, v164), splat(1)), splat((0i64 as i32) as u32));
														v171 = and_r(v162, v170);
														v172 = bic_r(v162, v170);
														v173 = any(&v171);
														if v173 {
															v181 = add_r(v163, R(core::array::from_fn(|r| vshlq_u32(sub_r(v164, v163).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = lda_u32(add64(a0, cat_w(add_r(add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v171);
															v189 = and_r(cle_r(v187, a3), splat(1));
															v190 = add_r(v181, splat(1u32 as u32));
															v192 = cne_r(v189, splat((0i64 as i32) as u32));
															v193 = bic_r(v171, v192);
															v194 = bsl_r(v193, v163, v190);
															v195 = bsl_r(v193, v181, v164);
															v196 = bsl_r(v171, v194, v163);
															v197 = bsl_r(v171, v195, v164);
															(v200, v201) = (v196, v197);
															break 'b26;
														} else {
															(v200, v201) = (v163, v164);
															break 'b26;
														}
													}
													v202 = bsl_r(v172, v200, v165);
													v203 = orr_r(v166, v172);
													v204 = bic_r(v162, v203);
													v205 = any(&v204);
													if v205 {
														(v162, v163, v164, v165, v166) = (v204, v200, v201, v202, v203);
														continue 'l20;
													} else {
														v175 = v202;
														break 'b21;
													}
												}
											} else {
												v175 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v142 {
											v214 = lda_u32(add64(a0, cat_w(add_r(add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v138);
											v218 = bsl_w(v138, orr_r(shl64(cat_w(v214, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v109), v141);
											v159 = v218;
											break 'b19;
										} else {
											v159 = v141;
											break 'b19;
										}
									} else {
										v159 = v141;
										break 'b19;
									}
								}
								v160 = bsl_w(v120, v159, v121);
								v145 = v160;
								break 'b16;
							} else {
								v145 = v121;
								break 'b16;
							}
						}
						v146 = bsl_w(v99, v145, splat64(0u64 as u64));
						v125 = v146;
						break 'b13;
					} else {
						v125 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v128 = lda_u64(add64(a0, cat_w(v94, R([vdupq_n_u32(0); 1]))), v100);
				v130 = bsl_w(v73, bsl_w(v100, v128, v125), v87);
				v78 = v130;
				break 'b5;
			} else {
				v78 = v87;
				break 'b5;
			}
		} else {
			v76 = ieec1b461b3a6f07c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v22, a1, a2, a3);
			v78 = v76;
			break 'b5;
		}
	}
	return v78;
}

/// `po_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25053082972f322e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v28: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a1, splat64(24u64 as u64));
			v18 = lda_u64(v17, v0);
			v19 = add64(a1, splat64(32u64 as u64));
			v20 = lda_u64(v19, v0);
			v21 = ibfc5808997a74f0b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v18, v20, a2);
			v22 = lda_u64(v17, v0);
			v23 = lda_u64(v19, v0);
			v24 = i2a5208dcafdd21d0(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v21);
			v25 = ibe3becf3ef84e25b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v21);
			v26 = i1cd429b3901c7056(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v22, v23, v24, v25);
			v30 = v26;
			break 'b3;
		} else {
			v28 = i1fb9c5a2a91658b1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i250d59d4b80532d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v25 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v26 = add64(a0, splat64(176u64 as u64));
				v27 = lda_u64(v26, v1);
				v28 = cat_w(v25, R([vdupq_n_u32(0); 1]));
				v30 = lda_u32(add64(v27, v28), v1);
				v32 = ceq_r(v30, splat(1u32 as u32));
				v33 = and_r(v1, v32);
				v34 = any(&v33);
				if v34 {
					v40 = i50fdd7964f2d31d1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, a2);
					v41 = cne_r(v40, splat(4294967295u32 as u32));
					(v44, v45) = (v33, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(if v11 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ceq_r(v30, splat(2u32 as u32));
				v50 = v49;
				v51 = and_r(v46, v50);
				v52 = lda_u64(v26, v51);
				v56 = lda_u32(add64(v52, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
				v57 = and_r(v56, splat(255u32 as u32));
				v59 = lda_u32(add64(a0, splat64(256u64 as u64)), v51);
				v62 = and_r(v49, ceq_r(v57, v59));
				v63 = and_r(v46, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v45);
				v65 = orr_r(v44, v63);
				v66 = bic_r(v46, v65);
				v67 = any(&v66);
				if v67 {
					v70 = lda_u64(v26, v66);
					v72 = lda_u32(add64(v70, v28), v66);
					v73 = ceq_r(v72, splat(2u32 as u32));
					v75 = orr_r(v73, ceq_r(v72, splat(4u32 as u32)));
					v78 = bsl_r(v66, orr_r(v75, ceq_r(v72, splat(5u32 as u32))), v64);
					v38 = v78;
					break 'b5;
				} else {
					v38 = v64;
					break 'b5;
				}
			} else {
				v38 = v45;
				break 'b5;
			}
		} else {
			v36 = i6ea16239ee38050b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2517d294bafcf67e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `delta_refer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253287539c78d997(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v61: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v58 = v21.wrapping_add(1u32);
								v34 = v58;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v61 = v20.wrapping_add(1u32);
					if v35 {
						if ((v61 < a2)) {
							(v20, v21) = (v61, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `probe_past`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25542690f636ec6a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: i64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(352u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		v9 = (v8 != 4294967295u32);
		if v9 {
			v11 = (((v7 as u64)) as *const u32).read_unaligned();
			v12 = icbd09e4cfce48eeb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a1, a2, v11);
			v14 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
			v15 = ge64s(v12, splat64(v14 as u64));
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2569a053c383b0e1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v53: R<1>;
	let mut v57: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v96: u32;
	let mut v104: u32;
	let mut v108: u32;
	let mut v119: u32;
	let mut v129: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words1(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v53 = bsl_r(v40, add_r(v29, splat(a3 as u32)), v29);
						(v28, v29) = (v40, v53);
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
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v57 = a0.wrapping_add(((v26 as u64)));
					(((v57 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v67 = 0u32;
						'l14: loop {
							v68 = v57.wrapping_add(8u64);
							(((v68.wrapping_add(((2u32.wrapping_mul(v67) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v96 = v67.wrapping_add(1u32);
								if v36 {
									if ((v96 < 4u32)) {
										v67 = v96;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v82 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v82.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v88 = a0.wrapping_add(360u64);
				(((v88 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v104 = 384u32;
						'l26: loop {
							'b31: {
								v108 = (((a0.wrapping_add(((v104.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v108 <= 4u32)) {
									v119 = (((a0.wrapping_add(((v104 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v119 != 4294967295u32)) {
										i43e6a46f6f031972(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v104);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v129 = (((a0.wrapping_add(((v104.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = (((a0.wrapping_add(((v104.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v134 = v104.wrapping_add(32u32);
								v136 = 4u32.wrapping_mul(v129).wrapping_add(7u32);
								v139 = v134.wrapping_add(((v136 & ((!7u32)))));
								v141 = v139.wrapping_add(8u32.wrapping_mul(v133));
								if v36 {
									if ((v141 < v26)) {
										v104 = v141;
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25993542f3ebc803(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25b960ba9e7593a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i1620152a71caccf2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a799406461a8c6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2717a7af521ca186(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v71: u32;
	let mut v81: R<1>;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v111: R<1>;
	let mut v118: R<1>;
	let mut v97: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v25 = fla((cx.fp as u64).wrapping_add(19968), 368);
	ib95a3b1706bc596c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v30 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 1]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(splat(a7 as u32), v34);
													v73 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v22, v33);
													v74 = fla((cx.fp as u64).wrapping_add(39680), 80);
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v73);
													v76 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v59, 80);
													v78 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, v74, v33, splat(v71 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a6, v72, v71, v78);
													if v60 {
														v97 = v71.wrapping_add(1u32);
														if v60 {
															if ((v97 < a3)) {
																v71 = v97;
																continue 'l25;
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
									v81 = add_r(splat(a7 as u32), v34);
									v83 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v84 = mul_r(splat(4u32 as u32), v81);
									{ let i = words1(v84); stj_u32(v59, splat(a5 as u32), |j| ((0u64.wrapping_add((v83 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i7af854df0a2cdeef(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, a6, v81, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b28: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v111 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
										{ let i = words1(v111); stj_u64(v59, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b28;
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
							v118 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v118;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v120 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v121 = bsl_r(v41, v120, v33);
						(v32, v33, v34) = (v41, v121, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i273ff4533c2bb584(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v66: bool;
	let mut v129: u32;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	'b3: {
		v2 = k;
		v19 = (cx.fp as u64).wrapping_add(6144);
		core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v23 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v22 as u32));
		v24 = fla((cx.fp as u64).wrapping_add(6912), 144);
		v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = fla((cx.fp as u64).wrapping_add(11520), 80);
		v28 = (l64(a0)[first(&v2) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v26 as u32));
			v35 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			i36d640cec0f73868(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v28, v26);
			v39 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 144), at((cx.fp as u64).wrapping_add(11520), iota(0), 80), &v2, 80);
	v43 = fla((cx.fp as u64).wrapping_add(7008), 144);
	v44 = (cx.fp as u64).wrapping_add(6152);
	v45 = (((v44 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v45 as u32), |j| (((cx.fp as u64).wrapping_add(7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v48 = 0u32;
	'l4: loop {
		'b9: {
			v49 = add64(v24, splat64(80u64 as u64));
			v51 = ((v48 as u64)).wrapping_mul(4u64);
			v52 = add64(v49, splat64(v51 as u64));
			v53 = (((v44 as u64)) as *const u32).read_unaligned();
			v55 = splat(if ((v48 < v53)) { u32::MAX } else { 0 });
			v56 = and_r(v2, v55);
			v57 = bic_r(v2, v55);
			v58 = (((base_on(&v56, (v19 as u64)) as u64)) as *const u64).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v2, splat((if any(&v57) { 0u32 } else { ((((v58.wrapping_shr(((16u32.wrapping_mul(v48) as u64)) as u32) as u32)) & 65535u32)) }) as u32), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v51 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v66 = any(&v2);
			if v66 {
				v129 = v48.wrapping_add(1u32);
				if v66 {
					if ((v129 < 4u32)) {
						v48 = v129;
						continue 'l4;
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
		v68 = fla((cx.fp as u64).wrapping_add(7016), 144);
		v69 = (cx.fp as u64).wrapping_add(6156);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v70 as u32), |j| (((cx.fp as u64).wrapping_add(7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(7048), 144);
		v73 = (((v69 as u64)) as *const u32).read_unaligned();
		v74 = fla((cx.fp as u64).wrapping_add(19456), 104);
		cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 104), at((cx.fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v76 = fla((cx.fp as u64).wrapping_add(19552), 104);
		v77 = ld_u32(((cx.fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v78 = add64(v74, splat64(80u64 as u64));
		v79 = (l64(v23)[first(&v2) & 7] as u64);
		v80 = (((cx.fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v81 = ib2f0b5195dce5d36(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v79, splat(v73 as u32), v80, v78);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v81, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v84 = fla((cx.fp as u64).wrapping_add(7020), 144);
		v85 = fla((cx.fp as u64).wrapping_add(6960), 144);
		v86 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v87 = fla((cx.fp as u64).wrapping_add(6956), 144);
		v88 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v86, v88), |j| (((cx.fp as u64).wrapping_add(7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v91 = fla((cx.fp as u64).wrapping_add(7024), 144);
		v92 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v92, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v97 = fla((cx.fp as u64).wrapping_add(7028), 144);
		v99 = lda_u64(add64(v23, splat64(352u64 as u64)), v2);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<1, 2>(v99))), |j| (((cx.fp as u64).wrapping_add(7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v103 = fla((cx.fp as u64).wrapping_add(7032), 144);
		v104 = ld_u32(((cx.fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v104, splat(32u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(7036), 144);
		v108 = ld_u32(((cx.fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v109 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v111 = add_r(mul_r(splat(4u32 as u32), v109), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v108, and_r(v111, splat(((!7u32)) as u32))), |j| (((cx.fp as u64).wrapping_add(7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v116 = fla((cx.fp as u64).wrapping_add(7040), 144);
		v117 = ld_u32(((cx.fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v118 = ld_u32(((cx.fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v117, mul_r(splat(8u32 as u32), v118)), |j| (((cx.fp as u64).wrapping_add(7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v122 = fla((cx.fp as u64).wrapping_add(7044), 144);
		v123 = ld_u32(((cx.fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v123, splat(16u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v126 = fla((cx.fp as u64).wrapping_add(14336), 144);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2755a1cc71f655b8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v36: R<1>;
	let mut v50: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v52: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: u64;
	let mut v97: R<1>;
	let mut v100: R<2>;
	let mut v103: u64;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((cx.fp as u64).wrapping_add(18176), 368);
	iab21a058797b8c55(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v3, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v3, 368);
	v26 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v29);
									v69 = fla((cx.fp as u64).wrapping_add(37632), 80);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v68);
									v71 = fla((cx.fp as u64).wrapping_add(49664), 80);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v64, 80);
									v73 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v69, v29, v48);
									v77 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v79 = bsl_r(v64, eq64(v73, v77), v49);
									v80 = bic_r(v64, v30);
									v81 = any(&v80);
									if v81 {
										v85 = bsl_r(v80, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v80, v85, v79);
										continue 'l7;
									} else {
										v52 = v79;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 1]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v88 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								v89 = fla((cx.fp as u64).wrapping_add(37632), 80);
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v88);
								v91 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v93 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v93)))[last(&v58)] as u32));
								v96 = a3.wrapping_add(4u64);
								v97 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v97);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v100 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(5u32 as u32));
								(((v96 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v100)))[last(&v58)] as u32));
								v103 = a3.wrapping_add(8u64);
								v104 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v104);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v107 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(6u32 as u32));
								(((v103 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v107)))[last(&v58)] as u32));
								v110 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v111 = orr_r(v30, v58);
								(v114, v115) = (v111, v110);
								break 'b17;
							} else {
								(v114, v115) = (v30, v31);
								break 'b17;
							}
						}
						v116 = bic_r(v41, v114);
						v117 = any(&v116);
						if v117 {
							v119 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v116, v18);
							v120 = bsl_r(v116, v119, v29);
							(v28, v29, v30, v31) = (v116, v120, v114, v115);
							continue 'l1;
						} else {
							(v34, v35) = (v114, v115);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i276d68b534486f17(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2773ee41aeafed2e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = idc1e7dc41f82a2e5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ie681b569a66d4fda(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = if4577e288a1071e9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = if3f1ca74bc3f7dd1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i278340e3c7d410e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i281b9682fe32e930(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i285ad9d288fb64ce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v3 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v12 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(26112), 64);
		cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
		v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v3);
		v34 = cne_r(v32, splat(0u32 as u32));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla((cx.fp as u64).wrapping_add(26112), 216);
			cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(7424), &v35, 216);
			v40 = fla((cx.fp as u64).wrapping_add(26296), 216);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(26296)) as *const u8, iota(0), 216);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v35);
			v44 = bsl_r(v35, v43, splat(0u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28a213217943d97c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v22: R<1>;
	let mut v48: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(splat64(a3 as u64), mul64(cat_w(v15, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v34 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v35 = ic11a1252513996b9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a1, v34);
					v36 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v37 = ic11a1252513996b9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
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
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28da91af5e04da72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ia369fd2f264d0732(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f00d556427ef80(cx: Cx) {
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
	i5f3168ccb158c42a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2922a5638913e37c(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v6 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla((cx.fp as u64).wrapping_add(5888), 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64).wrapping_add(5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5892), 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64).wrapping_add(5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(5896), 24);
	v15 = ic391a25d79920c9b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(5900), 24);
	v18 = ic391a25d79920c9b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64).wrapping_add(5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((cx.fp as u64).wrapping_add(7168), 80);
					v38 = fla((cx.fp as u64).wrapping_add(9728), 80);
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(22016), &v33, 80);
					cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v33, 80);
					v43 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla((cx.fp as u64).wrapping_add(7220), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla((cx.fp as u64).wrapping_add(5908), 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64).wrapping_add(5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(5904), 24);
			v57 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v6 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64).wrapping_add(5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla((cx.fp as u64).wrapping_add(12288), 24);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(5888), &v0, 24);
		return ;
	}
}

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2932edf381143f08(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: i64;
	let mut v31: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v43: bool;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v88: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v94: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v83: R<1>;
	let mut v120: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v132: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v162: R<1>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v158: R<1>;
	'b4: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v20 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
		v22 = cne_r(v20, splat(0u32 as u32));
		v23 = and_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add64(a1, splat64(24u64 as u64));
			v27 = lda_u64(v26, v23);
			v28 = add64(a1, splat64(32u64 as u64));
			v29 = lda_u64(v28, v23);
			v30 = ((-1i64 as i32) as i64);
			v31 = i1cd429b3901c7056(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v23, a0, v27, v29, splat64(v30 as u64), splat64(v30 as u64));
			(v39, v40, v41, v42) = (v23, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v11);
			'l3: loop {
				v43 = any(&v39);
				if v43 {
					v46 = clt_r(v40, v31);
					v47 = and_r(v39, v46);
					v48 = any(&v47);
					if v48 {
						'b17: {
							v51 = lda_u64(v26, v47);
							v52 = lda_u64(v28, v47);
							v53 = i441980ef782bddf4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v47, a0, v51, v52, splat64(v30 as u64), splat64(v30 as u64), v40);
							v54 = cne_r(v53, splat(4294967295u32 as u32));
							v55 = v54;
							v56 = and_r(v47, v55);
							v57 = any(&v56);
							if v57 {
								v60 = lda_u64(v26, v56);
								v61 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v62 = fla((cx.fp as u64).wrapping_add(10240), 8);
								v63 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v56, a0, v60, v61, v62);
								v65 = bsl_r(v56, ceq_r(v63, splat(1u32 as u32)), v54);
								v68 = v65;
								break 'b17;
							} else {
								v68 = v54;
								break 'b17;
							}
						}
						v69 = v68;
						v70 = and_r(v47, v69);
						v71 = fla((cx.fp as u64).wrapping_add(10240), 8);
						v72 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
						v75 = and_r(v68, eq64(v72, a2));
						v76 = and_r(v47, v75);
						v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v41);
						v78 = orr_r(v42, v76);
						v79 = bic_r(v47, v78);
						v80 = any(&v79);
						if v80 {
							v83 = bsl_r(v79, add_r(v40, splat(1u32 as u32)), v40);
							(v39, v40, v41, v42) = (v79, v83, v77, v78);
							continue 'l3;
						} else {
							(v34, v35) = (v78, v77);
							break 'b4;
						}
					} else {
						(v34, v35) = (v42, v41);
						break 'b4;
					}
				} else {
					(v34, v35) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v36 = bic_r(v4, v34);
		v37 = any(&v36);
		if v37 {
			(v90, v91, v92, v93) = (v36, splat(0u32 as u32), v34, v35);
			'l11: loop {
				'b20: {
					v94 = any(&v90);
					if v94 {
						v102 = lda_u32(add64(a1, splat64(52u64 as u64)), v90);
						v104 = clt_r(v91, v102);
						v105 = and_r(v90, v104);
						v106 = any(&v105);
						if v106 {
							'b26: {
								v113 = eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v91, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v114 = and_r(v105, v113);
								v115 = bic_r(v105, v114);
								v116 = bic_r(v115, v92);
								v117 = any(&v116);
								if v117 {
									v120 = i25053082972f322e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v116, a0, a1, v91);
									(v128, v129, v130, v131) = (v116, splat(0u32 as u32), v93, v92);
									'l25: loop {
										v132 = any(&v128);
										if v132 {
											v135 = clt_r(v129, v120);
											v136 = and_r(v128, v135);
											v137 = any(&v136);
											if v137 {
												v140 = fla((cx.fp as u64).wrapping_add(10240), 8);
												v141 = (words1(v129)[first(&v136) & 7] as u32);
												v142 = i147aace18cb7e4c9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v136, a0, a1, v91, v141, v140);
												v143 = ceq_r(v142, splat(1u32 as u32));
												v144 = v143;
												v145 = and_r(v136, v144);
												v146 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
												v149 = and_r(v143, eq64(v146, a2));
												v150 = and_r(v136, v149);
												v151 = bsl_r(v150, splat(if true { u32::MAX } else { 0 }), v130);
												v152 = orr_r(v131, v150);
												v153 = bic_r(v136, v152);
												v154 = any(&v153);
												if v154 {
													v158 = bsl_r(v153, add_r(v129, splat(1u32 as u32)), v129);
													(v128, v129, v130, v131) = (v153, v158, v151, v152);
													continue 'l25;
												} else {
													(v123, v124) = (v152, v151);
													break 'b26;
												}
											} else {
												(v123, v124) = (v131, v130);
												break 'b26;
											}
										} else {
											(v123, v124) = (v131, v130);
											break 'b26;
										}
									}
								} else {
									(v123, v124) = (v92, v93);
									break 'b26;
								}
							}
							v125 = bic_r(v105, v123);
							v126 = any(&v125);
							if v126 {
								v162 = bsl_r(v125, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v125, v162, v123, v124);
								continue 'l11;
							} else {
								(v96, v97) = (v123, v124);
								break 'b20;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b20;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b20;
					}
				}
				v98 = bic_r(v36, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b12;
			}
		} else {
			v88 = v35;
			break 'b12;
		}
	}
	return v88;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2938b920d48cf31a(cx: Cx) {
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
	i03dfcf9779dd770c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

