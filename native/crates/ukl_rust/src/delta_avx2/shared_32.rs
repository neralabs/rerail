//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b989b0e6c5b432b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, a2);
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = i2d2d24735f4196b2(cx, fp.wrapping_add(13312), v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = ia1b061b3c40193de(cx, fp.wrapping_add(13312), v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i1eb941a460186fdd(cx, fp.wrapping_add(13312), v42, v52, v53);
					v55 = i2d2d24735f4196b2(cx, fp.wrapping_add(13312), v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = ia1b061b3c40193de(cx, fp.wrapping_add(13312), v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64_o(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), a2))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32_o(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bf598240f651c2c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v100: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v101: u64;
	let mut v67: R<2>;
	let mut v102: u64;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i195719816d06ee6a(cx, fp.wrapping_add(18944), v23, a0, a3, a4);
			v27 = fla((fp as u64).wrapping_add(15616), 80);
			i3291427a7694ae4b(cx, fp.wrapping_add(18944), v23, a0, v26);
			v29 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i151aedc7069fe6e7(cx, fp.wrapping_add(18944), v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((fp as u64).wrapping_add(7168), 4);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v100 = v47.wrapping_shl(5u64 as u32);
						v48 = add64(v45, splat64(v100 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i195719816d06ee6a(cx, fp.wrapping_add(18944), v36, a0, a3, a4);
						v51 = fla((fp as u64).wrapping_add(15616), 80);
						i3291427a7694ae4b(cx, fp.wrapping_add(18944), v36, a0, v50);
						v53 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i151aedc7069fe6e7(cx, fp.wrapping_add(18944), v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let v: R<2> = v56; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v36, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v36, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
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
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla((fp as u64).wrapping_add(7168), 4);
			v101 = (fp as u64).wrapping_add(7168);
			v67 = fla((fp as u64).wrapping_add(8192), 4);
			v102 = (fp as u64).wrapping_add(8192);
			v68 = ia630cf0cf7fae730(cx, fp.wrapping_add(9216), v36, a0, v65, v101, v102);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r))));
				v88 = i02b4556c8eeca10f(cx, fp.wrapping_add(9216), v74, a0, v87);
				v89 = fla((fp as u64).wrapping_add(8320), 4);
				v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r))));
				v94 = lda_u32_o(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c324a1954edeb20(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words1(v31)[first(&v46) & 7] as u32);
					v49 = (words1(v19)[first(&v46) & 7] as u32);
					v50 = (words1(a2)[first(&v46) & 7] as u32);
					v51 = i21adad25e68418d7(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i4b238732b386ebee(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c521f56b6f03db7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ldg_u8_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `semi_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c6c6c50574dd77b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v26 = fla((fp as u64).wrapping_add(0), 4);
		v27 = (fp as u64).wrapping_add(0);
		v29 = add64(v26, splat64(a4.wrapping_sub(v27) as u64));
		v11 = ib568b58b78d1fda5(cx, fp.wrapping_add(7168), v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = ib568b58b78d1fda5(cx, fp.wrapping_add(7168), v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `delta_tab`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cd92ce5bd49c52a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (fp as u64).wrapping_add(11264);
	i74a80746513fcdc1(cx, fp.wrapping_add(22528), v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ce6e27f46b3f430(cx: Cx) {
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
	id194b61808f595f3(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d48dd10065968ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = i02b4556c8eeca10f(cx, fp.wrapping_add(17408), v0, a0, (lo::<1, 2>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = i02b4556c8eeca10f(cx, fp.wrapping_add(17408), v0, a0, (lo::<1, 2>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = i02b4556c8eeca10f(cx, fp.wrapping_add(17408), v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((fp as u64).wrapping_add(19200), 168);
	stj_u64(v0, add64(v22, v28), |j| (((fp as u64).wrapping_add(19200)).wrapping_add(j as u64 * 168)) as *mut u8);
	v61 = fla((fp as u64).wrapping_add(19208), 168);
	stj_u64(v0, add64(v36, v42), |j| (((fp as u64).wrapping_add(19208)).wrapping_add(j as u64 * 168)) as *mut u8);
	v65 = fla((fp as u64).wrapping_add(19216), 168);
	stj_u64(v0, v56, |j| (((fp as u64).wrapping_add(19216)).wrapping_add(j as u64 * 168)) as *mut u8);
	v67 = fla((fp as u64).wrapping_add(19224), 168);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19224)).wrapping_add(j as u64 * 168)) as *mut u8);
	v69 = ld_u64(((fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i4a69a8cad1077ab1(cx, fp.wrapping_add(30208), v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((fp as u64).wrapping_add(24576), 168);
	cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((fp as u64).wrapping_add(6400), 168);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((fp as u64).wrapping_add(11776), 168);
	cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `own_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8da05a97bbba450f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32_o(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dbd44ffb7156cf1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e69b754751ba6e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v16: R<2>;
	let mut v35: u64;
	let mut v40: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(splat(v12 as u32), a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = (v12 as u64);
					v40 = bsl_w(v31, orr_r(v13, splat64(v35.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v32 {
						v43 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v31, v43, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((fp as u64).wrapping_add(6912), 352);
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 7] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				i950c364095bd3f3f(cx, fp.wrapping_add(29696), v1, a0, a1, a2, a3, v16, a4);
				v47 = fla((fp as u64).wrapping_add(59392), 352);
				cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			} else {
				if68a38d0a6fe4922(cx, fp.wrapping_add(29696), v1, v18, a1, v22, a3, v16, a4);
				v51 = fla((fp as u64).wrapping_add(59392), 352);
				cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(59392), &v1, 352);
				break 'b11;
			}
		}
		v54 = fla((fp as u64).wrapping_add(18432), 352);
		cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ebbdc3274fd4db9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f3368ef287933d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v13, 1, v2, and_r(lo::<1, 2>(v9), splat(0xff)));
		return v14;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f3d0d4524326e68(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(32u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = ieeef6a4be8432976(cx, fp.wrapping_add(1536), v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = ieeef6a4be8432976(cx, fp.wrapping_add(1536), v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = if3a6d14ba3618fa1(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f642ae9814e672e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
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
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = i66e97e4abdc83e73(cx, fp.wrapping_add(8704), v3, a0, v19);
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

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f8d8f6f1277ed59(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i2d2d24735f4196b2(cx, fp.wrapping_add(9728), v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fa8d6d649c0742a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: i64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: u64;
	let mut v82: i64;
	let mut v83: R<2>;
	let mut v84: i64;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v109: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v176: R<1>;
	let mut v181: R<1>;
	let mut v179: R<1>;
	let mut v120: bool;
	let mut v142: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i17cb6ed76070f05a(cx, fp.wrapping_add(12288), v7, a1);
	if ((0u32 < v25)) {
		(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (0u32, splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
		'l3: loop {
			'b6: {
				v37 = add_r(splat(v28 as u32), a3);
				v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v40 = (v39 as u32);
				v42 = clt_r(v37, splat(v25 as u32));
				v43 = and_r(v7, v42);
				v44 = bic_r(v7, v42);
				v45 = any(&v43);
				if v45 {
					v49 = i9d574defcd0006a5(cx, fp.wrapping_add(12288), v43, a1, v37, a2);
					v50 = bsl_w(v43, v49, v29);
					v53 = v50;
					break 'b6;
				} else {
					v53 = v29;
					break 'b6;
				}
			}
			'b9: {
				v54 = bsl_w(v44, splat64((0i64 as i64) as u64), v53);
				v55 = (v40 == 3u32);
				if v55 {
					(v60, v61, v62) = (splat(if v55 { u32::MAX } else { 0 }), v30, v31);
					break 'b9;
				} else {
					v58 = (v40 == 1u32);
					if v58 {
						v75 = cge_r(v37, splat(v25 as u32));
						v76 = v75;
						v77 = bic_r(v7, v76);
						v78 = any(&v77);
						if v78 {
							v81 = a0.wrapping_add(24u64);
							v82 = (((v81 as u64)) as *const i64).read_unaligned();
							v83 = sub64(v54, splat64(v82 as u64));
							v84 = (((v81 as u64)) as *const i64).read_unaligned();
							v85 = ge64s(v54, splat64(v84 as u64));
							v87 = and_r(v85, ge64s(v83, splat64((0i64 as i64) as u64)));
							v90 = and_r(v87, lt64s(v83, splat64((4096i64 as i64) as u64)));
							v91 = and_r(v77, v90);
							v92 = bic_r(v77, v90);
							v95 = bsl_r(v92, splat(4294967295u32 as u32), bsl_r(v91, (lo::<1, 2>(v83)), v30));
							v96 = bsl_r(v77, v95, v31);
							v98 = bsl_r(v77, cne_r(v96, splat(4294967295u32 as u32)), v75);
							(v60, v61, v62) = (v98, v95, v96);
							break 'b9;
						} else {
							(v60, v61, v62) = (v75, v30, v31);
							break 'b9;
						}
					} else {
						(v60, v61, v62) = (splat(if v58 { u32::MAX } else { 0 }), v30, v31);
						break 'b9;
					}
				}
			}
			'b16: {
				v63 = v60;
				v64 = and_r(v7, v63);
				v65 = bic_r(v7, v63);
				v67 = bsl_r(v65, splat(0u32 as u32), bsl_r(v64, splat(1u32 as u32), v32));
				v68 = i78ffa9675422a403(cx, fp.wrapping_add(12288), v7, v67, a3, a4, a5);
				v69 = (a5 as i64);
				v71 = ceq_r(a3, splat(0u32 as u32));
				v72 = and_r(v7, v71);
				v73 = any(&v72);
				if v73 {
					((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v68);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v109 = ((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 != 0u32)) {
					'b23: {
						if v45 {
							v122 = i6caca95f13f08e2e(cx, fp.wrapping_add(12288), v43, a0, v54);
							v123 = bsl_w(v43, v122, v33);
							v126 = v123;
							break 'b23;
						} else {
							v126 = v33;
							break 'b23;
						}
					}
					v127 = bsl_w(v44, splat64(0u64 as u64), v126);
					v130 = i2c2c1f422cc5b921(cx, fp.wrapping_add(12288), v7, (lo::<1, 2>(and_r(v127, splat64(65535u64 as u64)))), a3, a4, a5);
					v133 = i2c2c1f422cc5b921(cx, fp.wrapping_add(12288), v7, (lo::<1, 2>(shr64(v127, (16u64 as u32) % 64))), a3, a4, a5);
					v135 = eq64(v127, splat64(1u64 as u64));
					v136 = and_r(v7, v135);
					v137 = bic_r(v7, v135);
					v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v34));
					v140 = i2c2c1f422cc5b921(cx, fp.wrapping_add(12288), v7, v139, a3, a4, a5);
					if v73 {
						'b36: {
							v142 = v25.wrapping_sub(v28);
							if ((v142 < a4)) {
								v146 = bsl_r(v72, splat(v142 as u32), v35);
								v150 = v146;
								break 'b36;
							} else {
								v148 = bsl_r(v72, splat(a4 as u32), v35);
								v150 = v148;
								break 'b36;
							}
						}
						v151 = cat_w(v150, R([vdupq_n_u32(0); 1]));
						v152 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v152 as u64), v151))[last(&v72)] as u64));
						if ((v40 == 1u32)) {
							v157 = a0.wrapping_add(40u64);
							v158 = (v130 as u64);
							v161 = v158.wrapping_add((((v133 as u64)).wrapping_shl(16u64 as u32)));
							v162 = (((v157 as u64)) as *const u64).read_unaligned();
							(((v157 as u64)) as *mut u64).write_unaligned(v162.wrapping_add(v161));
							v165 = a0.wrapping_add(32u64);
							v166 = (v140 as u64);
							v167 = (((v165 as u64)) as *const u64).read_unaligned();
							(((v165 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						} else {
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						}
					} else {
						(v115, v116, v117, v118) = (v127, v139, v35, v36);
						break 'b26;
					}
				} else {
					if v73 {
						'b29: {
							if ((v25.wrapping_sub(v28) < a4)) {
								v176 = bsl_r(v72, splat(v25 as u32), v36);
								v181 = v176;
								break 'b29;
							} else {
								v179 = bsl_r(v72, splat(v28.wrapping_add(a4) as u32), v36);
								v181 = v179;
								break 'b29;
							}
						}
						v182 = (words1(v181)[first(&v72) & 7] as u32);
						i09320e4802ee63c9(cx, fp.wrapping_add(12288), v72, a0, a1, a2, v28, v182);
						(v115, v116, v117, v118) = (v33, v34, v35, v181);
						break 'b26;
					} else {
						(v115, v116, v117, v118) = (v33, v34, v35, v36);
						break 'b26;
					}
				}
			}
			v120 = any(&v7);
			if v120 {
				v185 = v28.wrapping_add(a4);
				if v120 {
					if ((v185 < v25)) {
						(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (v185, v54, v61, v62, v67, v115, v116, v117, v118);
						continue 'l3;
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

/// `cache_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9034cff5125b3161(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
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
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = i1134e30e0bc4595c(cx, fp.wrapping_add(2560), v4, v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90789fcb8799f12b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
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
			v20 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90cc3aab01dcb0d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(0), v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `ch_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90e18ff045bedcca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v39: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	'b3: {
		v1 = k;
		v156 = fla((fp as u64).wrapping_add(0), 4);
		v157 = (fp as u64).wrapping_add(0);
		v158 = a3.wrapping_sub(v157);
		v159 = add64(v156, splat64(v158 as u64));
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v20 = (((a0.wrapping_add(188u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		if ((v20 == 4294967295u32)) {
			v39 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = fla((fp as u64).wrapping_add(14592), 352);
			v32 = fla((fp as u64).wrapping_add(25856), 352);
			ic11927fea4efa9bc(cx, fp.wrapping_add(37888), v1, a0, v20, 0u32, a1, 1u32, a2);
			v34 = fla((fp as u64).wrapping_add(67584), 352);
			cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(67584), &v1, 352);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(25856), &v1, 352);
			v37 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(37888), v1, v31);
			v39 = v37;
			break 'b3;
		}
	}
	'b6: {
		v41 = cne_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v1, v41);
		v43 = any(&v42);
		if v43 {
			v45 = i44a083cce78e90e0(cx, fp.wrapping_add(17920), v42, a0, v20, v39);
			v46 = fla((fp as u64).wrapping_add(14592), 80);
			i3291427a7694ae4b(cx, fp.wrapping_add(17920), v42, a0, v45);
			v48 = fla((fp as u64).wrapping_add(26624), 80);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v42, 80);
			v50 = i151aedc7069fe6e7(cx, fp.wrapping_add(17920), v42, v46, v39, splat(2u32 as u32));
			{ let v: R<2> = v50; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v42, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v42, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			(v54, v55) = (v42, 1u32);
			break 'b6;
		} else {
			(v54, v55) = (v7, v9);
			break 'b6;
		}
	}
	'b11: {
		v56 = bic_r(v1, v54);
		v57 = any(&v56);
		if v57 {
			'b12: {
				if ((v22 == 4294967295u32)) {
					v66 = splat(4294967295u32 as u32);
					break 'b12;
				} else {
					if v57 {
						v72 = fla((fp as u64).wrapping_add(14592), 352);
						v73 = fla((fp as u64).wrapping_add(25856), 352);
						ic11927fea4efa9bc(cx, fp.wrapping_add(37888), v56, a0, v22, 0u32, a1, 1u32, a2);
						v75 = fla((fp as u64).wrapping_add(67584), 352);
						cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(67584), &v56, 352);
						cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(25856), &v56, 352);
						v78 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(37888), v56, v72);
						v66 = v78;
						break 'b12;
					} else {
						v66 = splat(v9 as u32);
						break 'b12;
					}
				}
			}
			'b17: {
				v68 = cne_r(v66, splat(4294967295u32 as u32));
				v69 = and_r(v56, v68);
				v70 = any(&v69);
				if v70 {
					v81 = i44a083cce78e90e0(cx, fp.wrapping_add(17920), v69, a0, v22, v66);
					v82 = fla((fp as u64).wrapping_add(14592), 80);
					i3291427a7694ae4b(cx, fp.wrapping_add(17920), v69, a0, v81);
					v84 = fla((fp as u64).wrapping_add(26624), 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v69, 80);
					v86 = i151aedc7069fe6e7(cx, fp.wrapping_add(17920), v69, v82, v66, splat(2u32 as u32));
					{ let v: R<2> = v86; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v69, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v69, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v88 = bsl_r(v69, splat(4u32 as u32), splat(v55 as u32));
					v89 = orr_r(v54, v69);
					(v92, v93) = (v89, v88);
					break 'b17;
				} else {
					(v92, v93) = (v54, splat(v55 as u32));
					break 'b17;
				}
			}
			v94 = bic_r(v56, v92);
			v95 = any(&v94);
			if v95 {
				'b22: {
					if ((v24 == 4294967295u32)) {
						v102 = splat(4294967295u32 as u32);
						break 'b22;
					} else {
						if v95 {
							v108 = fla((fp as u64).wrapping_add(14592), 352);
							v109 = fla((fp as u64).wrapping_add(25856), 352);
							ic11927fea4efa9bc(cx, fp.wrapping_add(37888), v94, a0, v24, 0u32, a1, 1u32, a2);
							v111 = fla((fp as u64).wrapping_add(67584), 352);
							cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(67584), &v94, 352);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(25856), &v94, 352);
							v114 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(37888), v94, v108);
							v102 = v114;
							break 'b22;
						} else {
							v102 = splat(v9 as u32);
							break 'b22;
						}
					}
				}
				'b27: {
					v104 = cne_r(v102, splat(4294967295u32 as u32));
					v105 = and_r(v94, v104);
					v106 = any(&v105);
					if v106 {
						v117 = i44a083cce78e90e0(cx, fp.wrapping_add(17920), v105, a0, v24, v102);
						v118 = fla((fp as u64).wrapping_add(14592), 80);
						i3291427a7694ae4b(cx, fp.wrapping_add(17920), v105, a0, v117);
						v120 = fla((fp as u64).wrapping_add(26624), 80);
						cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v105, 80);
						v122 = i151aedc7069fe6e7(cx, fp.wrapping_add(17920), v105, v118, v102, splat(2u32 as u32));
						{ let v: R<2> = v122; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v105, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v105, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v158 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v124 = bsl_r(v105, splat(5u32 as u32), v93);
						v125 = orr_r(v92, v105);
						(v128, v129) = (v125, v124);
						break 'b27;
					} else {
						(v128, v129) = (v92, v93);
						break 'b27;
					}
				}
				v130 = bic_r(v94, v128);
				v131 = any(&v130);
				if v131 {
					'b32: {
						if ((v26 == 4294967295u32)) {
							v138 = splat(4294967295u32 as u32);
							break 'b32;
						} else {
							if v131 {
								v147 = fla((fp as u64).wrapping_add(14592), 352);
								v148 = fla((fp as u64).wrapping_add(25856), 352);
								ic11927fea4efa9bc(cx, fp.wrapping_add(37888), v130, a0, v26, 0u32, a1, 1u32, a2);
								v150 = fla((fp as u64).wrapping_add(67584), 352);
								cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(67584), &v130, 352);
								cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(25856), &v130, 352);
								v153 = i2a584ef6f9b2fc77(cx, fp.wrapping_add(37888), v130, v147);
								v138 = v153;
								break 'b32;
							} else {
								v138 = splat(v9 as u32);
								break 'b32;
							}
						}
					}
					v140 = cne_r(v138, splat(4294967295u32 as u32));
					v141 = and_r(v130, v140);
					v142 = bsl_r(v141, splat(6u32 as u32), v129);
					v143 = orr_r(v128, v141);
					v144 = bic_r(v130, v143);
					v145 = bsl_r(v144, splat(0u32 as u32), v142);
					v62 = v145;
					break 'b11;
				} else {
					v62 = v129;
					break 'b11;
				}
			} else {
				v62 = v93;
				break 'b11;
			}
		} else {
			v62 = splat(v55 as u32);
			break 'b11;
		}
	}
	return v62;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91650a946eb1c348(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = ie179b955e9b907f3(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(2048), v21, a0, v10);
			{ let v: R<2> = v24; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v21, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v21, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9171b29d02a98b76(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<1>;
	v10 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(25088), v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i9fe067fbecc18c0b(cx, fp.wrapping_add(25088), v10, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i3e2f36f8174a147d(cx, fp.wrapping_add(25088), v10, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = (fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v10, v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v10, v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (fp as u64).wrapping_add(21248);
			i084f30362d0bc79a(cx, fp.wrapping_add(25088), v10, v73, v100, v103, 8u32, v105, v107);
			v110 = (fp as u64).wrapping_add(28160);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 48);
			core::ptr::copy((v108 as u64) as *const u8, (v97 as u64) as *mut u8, 48);
			v115 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v120 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v10, v122);
			v124 = bic_r(v10, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v124, v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v148, v59, v153);
					v155 = if215711fc740445a(cx, fp.wrapping_add(25088), v148, v129, v154, v132, v115, v142, 1u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = if9aaa95a7e0d2ffb(cx, fp.wrapping_add(25088), v160, v129, v132, v115, v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v166, v59, v182);
								v185 = ibbd11a28a3e204f7(cx, fp.wrapping_add(25088), v166, v59, v129, v173, v176, v178, v180, v97, v132, v115, v155, 1u32, v183, and_r(v141, splat(268435455u32 as u32)));
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v167, v59, v201);
							v204 = ibbd11a28a3e204f7(cx, fp.wrapping_add(25088), v167, v59, v129, v192, v195, v197, v199, v97, v132, v115, v155, 1u32, v202, and_r(v141, splat(268435455u32 as u32)));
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

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i918bd65890d68a7c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib8ab14343b0f40e8(cx, fp.wrapping_add(1536), v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = ia75fd7b070722336(cx, fp.wrapping_add(1536), v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i919b6de3b80621b5(cx: Cx) {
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
	i944b71749995b3c0(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92a982c0dcfccec7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = iabc23e3484bbccb4(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92b7434a8e3a4124(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(39424), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(56320);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i9fe067fbecc18c0b(cx, fp.wrapping_add(39424), v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i3e2f36f8174a147d(cx, fp.wrapping_add(39424), v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = (fp as u64).wrapping_add(20992);
			v122 = (fp as u64).wrapping_add(27648);
			ic274448fc5f9cce2(cx, fp.wrapping_add(39424), v6, v52, v66, v69, true);
			v124 = (fp as u64).wrapping_add(58880);
			core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			core::ptr::copy((v122 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			v128 = (((v122.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v129 = (fp as u64).wrapping_add(34304);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v6, v52, v131);
			v133 = (fp as u64).wrapping_add(36352);
			i2aad52c6f8475174(cx, fp.wrapping_add(39424), v6, v132, v128);
			v135 = (fp as u64).wrapping_add(42496);
			core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
			core::ptr::copy((v133 as u64) as *const u8, (v129 as u64) as *mut u8, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v6, v52, v138);
			v141 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i66e97e4abdc83e73(cx, fp.wrapping_add(39424), v6, v52, v141);
			i379cbbc9e96044a8(cx, fp.wrapping_add(39424), v6, v121, v139, v142, v78, a30, a31, a27, a28, v77);
			return ;
		}
	}
}

/// `k0_pass_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92cecaf454bb77e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v39: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v188: u64;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: i64;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: R<1>;
	let mut v180: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(33280), v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i9fe067fbecc18c0b(cx, fp.wrapping_add(33280), v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i3e2f36f8174a147d(cx, fp.wrapping_add(33280), v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v9, v104);
			v106 = bic_r(v9, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(26624), 4);
					stj_u32(v106, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(26624)).wrapping_add(j as u64 * 4)) as *mut u8);
					v111 = fla((fp as u64).wrapping_add(19968), 200);
					v112 = fla((fp as u64).wrapping_add(26368), 4);
					v188 = (fp as u64).wrapping_add(26368);
					v113 = ia1cfd1a579d6d271(cx, fp.wrapping_add(33280), v106, v57, v71, v74, v97, v111, v188);
					v115 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v116 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v106, v57, v115);
					v117 = (fp as u64).wrapping_add(33280);
					core::ptr::copy((v57 as u64) as *const u8, (v117 as u64) as *mut u8, 176);
					v119 = (((v74 as u64)) as *const u64).read_unaligned();
					v121 = i66e97e4abdc83e73(cx, fp.wrapping_add(39936), v106, v117, ((v119 as u32)));
					v123 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v124 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v106, v57, v123);
					v126 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v127 = (v126 as u32);
					v128 = fla((fp as u64).wrapping_add(28160), 136);
					zrob((fp as u64).wrapping_add(28160), &v106, 136);
					zro(at((fp as u64).wrapping_add(28160), iota(0), 136), &v106, 32);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(28160)).wrapping_add(j as u64 * 136)) as *mut u8);
					v132 = fla((fp as u64).wrapping_add(28192), 136);
					zro(at((fp as u64).wrapping_add(28192), iota(0), 136), &v106, 32);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(28192)).wrapping_add(j as u64 * 136)) as *mut u8);
					v135 = fla((fp as u64).wrapping_add(28224), 136);
					zro(at((fp as u64).wrapping_add(28224), iota(0), 136), &v106, 64);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(28224)).wrapping_add(j as u64 * 136)) as *mut u8);
					v138 = fla((fp as u64).wrapping_add(28288), 136);
					stj_u8(v106, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(28288)).wrapping_add(j as u64 * 136)) as *mut u8);
					v140 = fla((fp as u64).wrapping_add(28292), 136);
					v142 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					stj_u32(v106, splat(((v142 as i32)) as u32), |j| (((fp as u64).wrapping_add(28292)).wrapping_add(j as u64 * 136)) as *mut u8);
					if v107 {
						(v147, v148) = (0u32, splat(v39 as u32));
						'l12: loop {
							v149 = add64(v128, splat64(32u64 as u64));
							v150 = (v147 as u64);
							v151 = v150.wrapping_mul(4u64);
							v152 = add64(v149, splat64(v151 as u64));
							v156 = bsl_r(v106, splat(400u32.wrapping_add(4u32.wrapping_mul(v127.wrapping_add(1u32))) as u32), v148);
							v160 = add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v97), splat(v147 as u32))));
							v163 = ld_u32((0u64.wrapping_add((v116 as u64))) as *const u8, ix_on(v106, v160), 1);
							stj_u32(v106, v163, |j| (((fp as u64).wrapping_add(28160).wrapping_add(32u64).wrapping_add((v151 as u64))).wrapping_add(j as u64 * 136)) as *mut u8);
							v165 = add64(v128, splat64(64u64 as u64));
							v166 = v150.wrapping_mul(8u64);
							v167 = add64(v165, splat64(v166 as u64));
							v172 = (((v71.wrapping_add((((4u32.wrapping_add(v147) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v173 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v106, v57, v172);
							stj_u64(v106, splat64(v173 as u64), |j| (((fp as u64).wrapping_add(28160).wrapping_add(64u64).wrapping_add((v166 as u64))).wrapping_add(j as u64 * 136)) as *mut u8);
							if v107 {
								v180 = v147.wrapping_add(1u32);
								if v107 {
									if ((v180 < 8u32)) {
										(v147, v148) = (v180, v156);
										continue 'l12;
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
				}
				v176 = i6ea3cf113aa7a46b(cx, fp.wrapping_add(33280), v106, v111, v128, v113, v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92f550f243030f44(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = id8df326d953993b2(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 7] as u32);
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rel_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9312600e2c3a4a18(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i25373c793e61d841(cx, fp.wrapping_add(0), v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i931f04344acf9785(cx: Cx) {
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
	iee4dffbf1343aeb7(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i936e784fb374e90b(cx: Cx) {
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
	idbe9708d2a8a34d9(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93729cce8218e5b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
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
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v2, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v57, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v63, |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v72, |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v79, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i937c3b6e478ed294(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
}

