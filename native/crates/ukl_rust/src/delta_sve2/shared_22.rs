//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ow_hash_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i405250275705b8e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<4>;
	let mut v31: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v43: u32;
	v1 = k;
	v10 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = add_r(a3, splat(0u32 as u32));
	v14 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v11), 1);
	(v16, v17, v18) = (v1, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(splat(v17 as u32), v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					v31 = add64(add64(splat64(a2 as u64), cat_w(a3, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
					v33 = (2u32.wrapping_mul(v17) as u64);
					v35 = ld_u16((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64).wrapping_add((v33 as u64))) as *const u8, ix_on(v25, a3), 1);
					v37 = ie5b409f8a58b1518(cx, fp.wrapping_add(10240), v25, a0, a1, v35);
					v39 = if3a19ac111e31064(cx, fp.wrapping_add(10240), v25, v10, 0u32, v18, v37);
					v40 = bsl_w(v25, v39, v18);
					if v26 {
						v43 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v25, v43, v40);
						continue 'l1;
					} else {
						v21 = v40;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i405f947e7287d203(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: i64, a4: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v26: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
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
			i199bd405137da707(cx, fp.wrapping_add(33792), v0, a0, v13, 0u32, a1, 1u32, a2, v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v24 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v0, v17);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v35, a0, splat(v13 as u32), v29, splat(2u32 as u32));
							v40 = eq64(v39, splat64(a3 as u64));
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v42, a0, splat(v13 as u32), v29, splat(3u32 as u32));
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
							v57 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v35, v17);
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

/// `rel_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4081054453975a81(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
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
			v16 = if109092ab923e012(cx, fp.wrapping_add(0), v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `ch_in_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i409f60988d6f4b0b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	'b5: {
		v4 = k;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v18 = i99e1724416cc1857(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 2u32);
		v19 = i99e1724416cc1857(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 3u32);
		v21 = ceq_r(a2, splat(0u32 as u32));
		v22 = and_r(v4, v21);
		v23 = lt64s(v19, splat64((0i64 as i64) as u64));
		v24 = bic_r(v4, v22);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v28 = ceq_r(a2, splat(1u32 as u32));
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = and_r(v23, ge64s(v18, splat64((0i64 as i64) as u64)));
						v38 = and_r(v36, lt64s(v18, splat64((64i64 as i64) as u64)));
						v39 = v38;
						v40 = and_r(v29, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add_r(a3, splat(24u32 as u32));
							v52 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v40, v49), 1);
							v57 = bsl_r(v40, ne64(and_r(shrv64(v52, and_r(lo::<2, 4>(v18), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v38);
							v60 = v57;
							break 'b9;
						} else {
							v60 = v38;
							break 'b9;
						}
					}
					v61 = bsl_r(v29, v60, v23);
					v62 = orr_r(v22, v29);
					(v44, v45) = (v62, v61);
					break 'b8;
				} else {
					(v44, v45) = (v22, v23);
					break 'b8;
				}
			}
			v46 = bic_r(v24, v44);
			v47 = any(&v46);
			if v47 {
				'b14: {
					v64 = ge64s(v19, splat64((0i64 as i64) as u64));
					v65 = v64;
					v66 = and_r(v46, v65);
					v67 = any(&v66);
					if v67 {
						v70 = add_r(a3, splat(0u32 as u32));
						v73 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v66, v70), 1);
						v77 = bsl_r(v66, eq64(v18, sx64(v73)), v64);
						v80 = v77;
						break 'b14;
					} else {
						v80 = v64;
						break 'b14;
					}
				}
				v81 = bsl_r(v46, v80, v45);
				v33 = v81;
				break 'b5;
			} else {
				v33 = v45;
				break 'b5;
			}
		} else {
			v33 = v23;
			break 'b5;
		}
	}
	return v33;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40a88036d4802e70(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: u32;
	let mut v36: R<2>;
	let mut v40: u32;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v73: R<2>;
	let mut v91: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	'b5: {
		v2 = k;
		v8 = 0u32;
		v18 = icc9ab396eef90b47(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v20 = lo::<2, 4>(shr64(v18, (32u64 as u32) % 64));
		v21 = lo::<2, 4>(v18);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v32 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v32 > 15u32)) {
					v40 = 15u32;
					break 'b6;
				} else {
					v40 = v32;
					break 'b6;
				}
			}
			v43 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v40)) as u32), v21);
			v44 = i01f52b41d832f55b(cx, fp.wrapping_add(5632), v25, a0, v20, v43, 1u32);
			v45 = lo::<2, 4>(v44);
			v46 = cge_r(v45, splat(240u32 as u32));
			v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
			v50 = bic_r(v25, v49);
			v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
			v54 = cgt_r(v52, v21);
			v55 = and_r(v25, v54);
			v56 = orr_r(v24, v55);
			v57 = bic_r(v25, v56);
			v58 = any(&v57);
			if v58 {
				'b12: {
					v60 = sub_r(a3, v52);
					v62 = i01f52b41d832f55b(cx, fp.wrapping_add(5632), v57, a0, v20, sub_r(v43, v52), 1u32);
					v63 = lo::<2, 4>(v62);
					v65 = ceq_r(v63, splat(255u32 as u32));
					v66 = and_r(v57, v65);
					v67 = bic_r(v57, v65);
					v68 = any(&v66);
					if v68 {
						(v88, v89, v90) = (v66, v66, splat(v8 as u32));
						'l11: loop {
							v91 = any(&v88);
							if v91 {
								v93 = iota(cx.lid0 % 32);
								v94 = (words2(v93)[first(&v88) & 7] as u32);
								v96 = ceq_r(v93, splat(v94 as u32));
								v97 = and_r(v88, v96);
								v98 = (words2(v60)[first(&v97) & 7] as u32);
								v99 = ic1c2e4f38e6dc6de(cx, fp.wrapping_add(3584), v97, a0, a1, a2, 4u32, v98);
								v100 = bsl_r(v97, splat(v99 as u32), v90);
								v101 = bic_r(v88, v97);
								(v88, v89, v90) = (v101, v97, v100);
								continue 'l11;
							} else {
								v103 = bsl_r(v66, v90, v63);
								v73 = v103;
								break 'b12;
							}
						}
					} else {
						v73 = v63;
						break 'b12;
					}
				}
				v75 = cge_r(v73, splat(240u32 as u32));
				v76 = and_r(v67, v75);
				v77 = orr_r(v56, v76);
				v78 = bic_r(v57, v77);
				v79 = ceq_r(v73, splat(0u32 as u32));
				v82 = orr_r(v79, cgt_r(v73, v60));
				v83 = bic_r(v78, v82);
				v86 = bsl_r(v78, bsl_r(v83, sub_r(v60, v73), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
				v36 = v86;
				break 'b5;
			} else {
				v36 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v36 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `own_live`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40ad03bfd7bf2886(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v16 = id75bf4a99f3e4f4e(cx, fp.wrapping_add(15360), v3, a3, a4);
		v18 = ceq_r(v16, R([vdupq_n_u32(0); 2]));
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = add64(a3, splat64(60u64 as u64));
				v24 = lda_u32(v23, v20);
				v26 = ceq_r(v24, splat(4294967295u32 as u32));
				v27 = bic_r(v20, v26);
				v28 = any(&v27);
				if v28 {
					v33 = lda_u32(v23, v27);
					v34 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(18944), v27, a3, a4, v33);
					v35 = bsl_w(v27, v34, splat64((0i64 as i64) as u64));
					v38 = v35;
					break 'b6;
				} else {
					v38 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v40, v41, v42, v43, v44, v45) = (v20, a1, 0u32, splat(v15 as u32), splat(if false { u32::MAX } else { 0 }), v19);
			'l7: loop {
				'b12: {
					v46 = any(&v40);
					if v46 {
						v53 = cne_r(v41, a2);
						v55 = and_r(v53, cne_r(v41, splat(4294967295u32 as u32)));
						v58 = and_r(v55, splat(if ((v42 < 65u32)) { u32::MAX } else { 0 }));
						v59 = and_r(v40, v58);
						v60 = any(&v59);
						if v60 {
							'b15: {
								v63 = fla((fp as u64).wrapping_add(9728), 80);
								v64 = (l64(a0)[first(&v59) & 7] as u64);
								v66 = eq64(a0, splat64(v64 as u64));
								v67 = bic_r(v59, v66);
								v68 = any(&v67);
								if v68 {
									v71 = (fp as u64).wrapping_add(9728);
									v72 = (fp as u64).wrapping_add(24064);
									if143cf791fb7c414(cx, fp.wrapping_add(15360), v59, a0, v41, v71.wrapping_sub(v72));
									break 'b15;
								} else {
									v76 = (fp as u64).wrapping_add(9728);
									v77 = (fp as u64).wrapping_add(24064);
									ib96f4408062a99c9(cx, fp.wrapping_add(15360), v59, v64, v41, v76.wrapping_sub(v77));
									break 'b15;
								}
							}
							v82 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v83 = bsl_r(v59, v82, v43);
							v84 = i72e3ce5804823b7a(cx, fp.wrapping_add(15360), v59, v63, a3, v38, a4);
							v85 = v84;
							v86 = and_r(v59, v85);
							v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v44);
							v88 = orr_r(v45, v86);
							v89 = bic_r(v59, v88);
							v90 = bsl_r(v89, v83, v41);
							v91 = any(&v89);
							if v91 {
								v93 = v42.wrapping_add(1u32);
								(v40, v41, v42, v43, v44, v45) = (v89, v90, v93, v83, v87, v88);
								continue 'l7;
							} else {
								(v48, v49) = (v88, v87);
								break 'b12;
							}
						} else {
							(v48, v49) = (v45, v44);
							break 'b12;
						}
					} else {
						(v48, v49) = (v45, v44);
						break 'b12;
					}
				}
				v50 = bic_r(v20, v48);
				v51 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), v49);
				v31 = v51;
				break 'b5;
			}
		} else {
			v31 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v31;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40bc0926b3a9488c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i00339cd243e90dd6(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = id51d00685a834511(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = id8af09846a2b7192(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40c0014d4e541929(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v44: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla((fp as u64).wrapping_add(2048), 4);
		v44 = (fp as u64).wrapping_add(2048);
		v14 = ie64c1c34835fc762(cx, fp.wrapping_add(3072), v0, a0, a6, v44, a7);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = sx64(a4);
				v26 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
				i11e79093f911fcb1(cx, fp.wrapping_add(3072), v18, a1, 1u32, v22, v23, v24, v25, a5, v26);
				v28 = icc95f7001b3f88ae(cx, fp.wrapping_add(3072), v18, a0, a6, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i8773c92998b60e9b(cx, fp.wrapping_add(3072), v31, a0, a1, a2, a3, a4, v28, a7);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40e33ebe3b81cc52(cx: Cx) {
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
	i0cee4c2fcbbf526a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4101ca33d222d551(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v98, v48, v102);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wn_gfind`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i413871207be60493(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v37: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v4 = k;
		v14 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v16 = (!((v14 != 0u64)));
		if v16 {
			v23 = splat(if v16 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
			v21 = cgt_r(a4, splat(v20 as u32));
			v23 = v21;
			break 'b3;
		}
	}
	'b6: {
		v24 = v23;
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(1280), 4);
			v37 = (fp as u64).wrapping_add(1280);
			v30 = i21e7e2b11cba1b98(cx, fp.wrapping_add(6656), v26, splat64(a0 as u64), splat64(a1 as u64), a2, a4, false, splat64((0i64 as i64) as u64), v37);
			v31 = i66f0f579c62f48ad(cx, fp.wrapping_add(6656), v26, splat64(a0 as u64), 0u32, a3, v37, v30);
			v32 = bsl_r(v26, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b6;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v35;
}

/// `atoms_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i413e3f991a5a3229(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	let mut v26: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v26 = (((v8.wrapping_add(((v21.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v26;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i415a4900e3f5e5b6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i71221cbb7d94cf64(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = ia91bcaf865a83205(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, splat(a8 as u32), splat(a9 as u32), splat(a10 as u32), sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `own_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i416a9260040de69d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v53: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: i64;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v77: R<2>;
	let mut v119: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v121: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v191: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v231: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v239: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v181: R<2>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ib53a0bfc705036a4(cx, fp.wrapping_add(12288), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<2, 4>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = id21c91c52331dd0a(cx, fp.wrapping_add(12288), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
										v131 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(12288), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(12288), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = ib53a0bfc705036a4(cx, fp.wrapping_add(12288), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = id21c91c52331dd0a(cx, fp.wrapping_add(12288), v198, a0, a2, v207);
									v211 = i39677bf322b423d6(cx, fp.wrapping_add(12288), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i9e3177730ae5fc3d(cx, fp.wrapping_add(12288), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<2, 4>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = i2ebc8dd64660c3f8(cx, fp.wrapping_add(12288), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<2, 4>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = ib53a0bfc705036a4(cx, fp.wrapping_add(12288), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i417510602cf70a89(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v131: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v132: R<2>;
	let mut v188: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v190: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v225: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v219: R<2>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v25 = 0u32;
		v36 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v37 = (fp as u64).wrapping_add(10240);
		v38 = (fp as u64).wrapping_add(71168);
		i32ac44ef0875a4aa(cx, fp.wrapping_add(43520), v4, a0, a1, a2, a3, a4, a6, a7, v37.wrapping_sub(v38));
		v41 = fla((fp as u64).wrapping_add(10240), 296);
		v42 = (l64(v41)[first(&v4) & 7] as u64);
		core::ptr::copy((v42 as u64) as *const u8, (v37 as u64) as *mut u8, 296);
		v46 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v47 = ceq_r(v46, splat(6u32 as u32));
		v50 = orr_r(v47, ceq_r(v46, splat(8u32 as u32)));
		v51 = and_r(v4, v50);
		v52 = any(&v51);
		if v52 {
			if ((a11 != 0u64)) {
				i933ab1dc8549cd14(cx, fp.wrapping_add(43520), v51, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v57, v58) = (v51, 1u32);
				break 'b5;
			} else {
				(v57, v58) = (v51, 1u32);
				break 'b5;
			}
		} else {
			(v57, v58) = (v18, v25);
			break 'b5;
		}
	}
	'b10: {
		v59 = bic_r(v4, v57);
		v60 = any(&v59);
		if v60 {
			'b11: {
				v65 = i5faff48d352b866a(cx, fp.wrapping_add(43520), v59, a1, a7, a8, a9);
				v67 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
				v68 = and_r(v59, v67);
				v69 = any(&v68);
				if v69 {
					v74 = i86670227909af2fc(cx, fp.wrapping_add(43520), v68, v37, a8, a5, a9, a10, a11, a12);
					v75 = bsl_r(v68, v74, splat(v58 as u32));
					v76 = orr_r(v57, v68);
					(v79, v80) = (v76, v75);
					break 'b11;
				} else {
					(v79, v80) = (v57, splat(v58 as u32));
					break 'b11;
				}
			}
			v81 = bic_r(v59, v79);
			v82 = any(&v81);
			if v82 {
				'b16: {
					v85 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v89 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v85 as u32), a8), splat(1u32 as u32))));
					v92 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v81, v89), 1);
					v93 = fla((fp as u64).wrapping_add(29440), 184);
					v94 = fla((fp as u64).wrapping_add(35328), 184);
					v95 = (fp as u64).wrapping_add(35328);
					v96 = (fp as u64).wrapping_add(61952);
					if5d1c5db3e2feaeb(cx, fp.wrapping_add(43520), v81, a0, a2, v92, a3, v36, v95.wrapping_sub(v96));
					cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(35328), &v81, 184);
					v103 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v92), splat(0u32 as u32))));
					v106 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v81, v103), 1);
					v107 = v106;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v82 {
								'b30: {
									if ((a10 == 3u32)) {
										v166 = idb9df611222cf399(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
										v167 = lo::<2, 4>(v166);
										v169 = lo::<2, 4>(shr64(v166, (32u64 as u32) % 64));
										v170 = ia47f9d5c73a2cd1d(cx, fp.wrapping_add(43520), v81, v93, v169, v167);
										(v185, v186, v187) = (v81, v170, splat(if false { u32::MAX } else { 0 }));
										'l29: loop {
											'b42: {
												v188 = any(&v185);
												if v188 {
													v205 = cne_r(v186, splat(4294967295u32 as u32));
													v208 = and_r(v205, ceq_r(v187, R([vdupq_n_u32(0); 2])));
													v209 = and_r(v185, v208);
													v210 = any(&v209);
													if v210 {
														v213 = iba219f2807706657(cx, fp.wrapping_add(43520), v209, splat64(v37 as u64), a8, v93, v107, a9, v186);
														v214 = bsl_r(v209, v213, v187);
														v215 = bic_r(v209, v79);
														v216 = any(&v215);
														if v216 {
															v219 = i233289217b2c50a8(cx, fp.wrapping_add(43520), v215, v93, v169, v167, v186);
															(v185, v186, v187) = (v215, v219, v214);
															continue 'l29;
														} else {
															v190 = v214;
															break 'b42;
														}
													} else {
														v190 = v187;
														break 'b42;
													}
												} else {
													v190 = v187;
													break 'b42;
												}
											}
											v191 = and_r(v190, splat(1));
											v192 = add_r(a9, splat(12u32 as u32));
											v195 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v192), 1);
											v201 = cne_r(v191, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
											v202 = bic_r(v81, v201);
											v203 = bsl_r(v202, splat(0u32 as u32), splat(1u32 as u32));
											v177 = v203;
											break 'b30;
										}
									} else {
										v172 = i293b9274142144a4(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
										v173 = v172;
										v174 = bic_r(v81, v173);
										v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
										v177 = v175;
										break 'b30;
									}
								}
								'b43: {
									v178 = ceq_r(v177, splat(1u32 as u32));
									v181 = and_r(v178, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
									v182 = and_r(v81, v181);
									v183 = any(&v182);
									if v183 {
										i933ab1dc8549cd14(cx, fp.wrapping_add(43520), v182, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
										break 'b43;
									} else {
										break 'b43;
									}
								}
								v225 = bsl_r(v81, v177, v80);
								v72 = v225;
								break 'b10;
							} else {
								v72 = v80;
								break 'b10;
							}
						}
					}
				}
				v111 = add_r(a9, splat(24u32 as u32));
				v114 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v111), 1);
				v115 = idb9df611222cf399(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
				v116 = lo::<2, 4>(v115);
				v118 = lo::<2, 4>(shr64(v115, (32u64 as u32) % 64));
				v119 = ia47f9d5c73a2cd1d(cx, fp.wrapping_add(43520), v81, v93, v118, v116);
				(v126, v127, v128) = (v81, v119, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v129 = any(&v126);
						if v129 {
							v135 = cne_r(v127, splat(4294967295u32 as u32));
							v136 = and_r(v126, v135);
							v137 = any(&v136);
							if v137 {
								'b39: {
									v140 = iba219f2807706657(cx, fp.wrapping_add(43520), v136, splat64(v37 as u64), a8, v93, v107, a9, v127);
									v141 = v140;
									v142 = and_r(v136, v141);
									v143 = any(&v142);
									if v143 {
										'b44: {
											if ((a11 != 0u64)) {
												i5414abffecf4b728(cx, fp.wrapping_add(43520), v142, a7, a8, a11, add_r(a12, v128), splat((1i64 as i32) as u32), v114, v127);
												break 'b44;
											} else {
												break 'b44;
											}
										}
										v158 = bsl_r(v142, add_r(v128, splat(1u32 as u32)), v128);
										v149 = v158;
										break 'b39;
									} else {
										v149 = v128;
										break 'b39;
									}
								}
								v150 = bic_r(v136, v79);
								v151 = any(&v150);
								if v151 {
									v160 = i233289217b2c50a8(cx, fp.wrapping_add(43520), v150, v93, v118, v116, v127);
									(v126, v127, v128) = (v150, v160, v149);
									continue 'l19;
								} else {
									v131 = v149;
									break 'b28;
								}
							} else {
								v131 = v128;
								break 'b28;
							}
						} else {
							v131 = v128;
							break 'b28;
						}
					}
					v132 = bsl_r(v81, v131, v80);
					v72 = v132;
					break 'b10;
				}
			} else {
				v72 = v80;
				break 'b10;
			}
		} else {
			v72 = splat(v58 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `blob_find`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i418183ffeb9171e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v59: R<2>;
	let mut v73: bool;
	let mut v84: bool;
	let mut v75: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v142: u64;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v106: u32;
	let mut v129: R<2>;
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
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = fla((fp as u64).wrapping_add(6400), 384);
		v20 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v21 = (l64(a0)[first(&v4) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = (fp as u64).wrapping_add(38656);
			v28 = (fp as u64).wrapping_add(94208);
			i03a8f3bba63350a2(cx, fp.wrapping_add(75776), v4, a0, a1, v27.wrapping_sub(v28));
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(38656);
			v33 = (fp as u64).wrapping_add(94208);
			i0fe57e9ecf0dca34(cx, fp.wrapping_add(75776), v4, v21, a1, v32.wrapping_sub(v33));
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
	v49 = i94256fa14f289fee(cx, fp.wrapping_add(32256), v4, v18);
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
									v95 = ieb52b72c7efd60e1(cx, fp.wrapping_add(32256), v92, a0, a1, v52, splat(v71 as u32));
									v97 = ((v71 as u64)).wrapping_mul(8u64);
									v142 = v97.wrapping_shl(5u64 as u32);
									v99 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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
							v78 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
							v79 = and_r(v76, v78);
							v80 = bic_r(v76, v79);
							v81 = bic_r(v80, v53);
							v82 = any(&v81);
							if v82 {
								v109 = ieb52b72c7efd60e1(cx, fp.wrapping_add(32256), v81, a0, a1, v52, splat(4u32 as u32));
								{ let v = (lo::<2, 4>(v109)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v112 = add64(v139, splat64(128u64 as u64));
								v113 = ieb52b72c7efd60e1(cx, fp.wrapping_add(32256), v81, a0, a1, v52, splat(5u32 as u32));
								{ let v = (lo::<2, 4>(v113)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v116 = add64(v139, splat64(256u64 as u64));
								v117 = ieb52b72c7efd60e1(cx, fp.wrapping_add(32256), v81, a0, a1, v52, splat(6u32 as u32));
								{ let v = (lo::<2, 4>(v117)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
							v129 = i94256fa14f289fee(cx, fp.wrapping_add(32256), v126, v18);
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

/// `ch_is_agg`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4200e37bbee83176(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v9: R<4>;
	let mut v11: u32;
	v1 = k;
	v8 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v9 = i99e1724416cc1857(cx, fp.wrapping_add(8192), v1, a0, v8, a2, 4u32);
	v11 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
	return eq64(v9, splat64(((v11 as i64)) as u64));
}

/// `reach`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4226138c877007b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `rel_create`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4243c753ffc7f90d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v38: R<2>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = id139beb5ab48adf6(cx, fp.wrapping_add(3584), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words2(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = if3c01f0a386c6252(cx, fp.wrapping_add(3584), v30, a6);
			iffafcd94362b3d4d(cx, fp.wrapping_add(3584), v30, a0, v82, v83, a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			iffafcd94362b3d4d(cx, fp.wrapping_add(3584), v30, a0, v89, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v86, 1u32, 6u32);
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i42487ccf0b9eda51(cx: Cx) {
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
	i63e7772fcc3a07d4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i42dde2e3df983313(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v8: R<4>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = ia72fdb3431f7f5bf(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43119375fb1b7f9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i432a39065c9b7c6c(cx: Cx) {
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
	i0f7f9e761d05541a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_stats`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4333d147726eb059(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v0: R<2>;
	let mut v29: i64;
	let mut v33: i64;
	let mut v37: u64;
	let mut v41: i64;
	let mut v45: u64;
	let mut v49: i64;
	let mut v53: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: i64;
	let mut v69: i64;
	let mut v73: i64;
	let mut v74: u64;
	let mut v75: u64;
	v0 = k;
	v29 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v33 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v37 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v41 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v45 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v61 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v65 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v69 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v74 = (fp as u64).wrapping_add(3584);
	v75 = a2.wrapping_add(v74);
	(((v75.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v29);
	(((v75.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v33);
	(((v75.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v65);
	(((v75.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v69);
	(((v75.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v73);
	(((v75.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v37);
	(((v75.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v41);
	(((v75.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v45);
	(((v75.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v49);
	(((v75.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v53);
	(((v75.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v57);
	(((v75.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	return ;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43566b3a8e3cbd8f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v126: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(80896);
	i9c8e94a77e689ade(cx, fp.wrapping_add(64000), v6, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v6) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(64000), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(64000), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(83968);
					i1823c025cb38e480(cx, fp.wrapping_add(64000), v105, v55, v70, v73, true, v109.wrapping_sub(v110));
					v114 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v116 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v117 = v70.wrapping_add(4u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					v119 = if4d177b29973b08b(cx, fp.wrapping_add(64000), v105, v55, v118);
					v120 = fla((fp as u64).wrapping_add(33792), 64);
					v121 = (fp as u64).wrapping_add(33792);
					v122 = (fp as u64).wrapping_add(67072);
					id1eaa9e3d22215b1(cx, fp.wrapping_add(64000), v105, v119, v116, v121.wrapping_sub(v122));
					v126 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = (((v117 as u64)) as *const u32).read_unaligned();
					v128 = if4d177b29973b08b(cx, fp.wrapping_add(64000), v105, v55, v127);
					v130 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = if4d177b29973b08b(cx, fp.wrapping_add(64000), v105, v55, v130);
					v132 = fla((fp as u64).wrapping_add(64000), 64);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v105, 64);
					v134 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v136 = lda_u32_o(add64(v134, splat64(4u64 as u64)), v105);
					v137 = fla((fp as u64).wrapping_add(38144), 104);
					v138 = (fp as u64).wrapping_add(38144);
					v139 = (fp as u64).wrapping_add(77824);
					i5034a73bdd5b3a4e(cx, fp.wrapping_add(64000), v105, splat64(v131 as u64), v108, v136, v138.wrapping_sub(v139));
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v147 = lda_u32_o(add64(v126, splat64(36u64 as u64)), v105);
					v149 = cne_r(v147, splat(0u32 as u32));
					v150 = bic_r(v105, v149);
					v151 = bsl_r(v150, v143, v145);
					v152 = fla((fp as u64).wrapping_add(45056), 288);
					v153 = (fp as u64).wrapping_add(45056);
					v154 = (fp as u64).wrapping_add(89088);
					i8f58991025432f93(cx, fp.wrapping_add(64000), v105, v108, splat64(v128 as u64), v153.wrapping_sub(v154));
					v158 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(0u64)) as *const u8, iota(0), 288);
					v160 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(32u64)) as *const u8, iota(0), 288);
					v161 = i10104a0b6152b040(cx, fp.wrapping_add(64000), v105, v114);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v105, 64);
					v163 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v165 = lda_u32_o(add64(v163, splat64(4u64 as u64)), v105);
					v168 = clt_r(v96, mul_r(v161, v165));
					v169 = and_r(v105, v168);
					v170 = any(&v169);
					if v170 {
						i0d876cc487d43381(cx, fp.wrapping_add(64000), v169, v108, splat64(v128 as u64), v152, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v105, 64);
					v177 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v179 = lda_u32_o(add64(v177, splat64(0u64 as u64)), v105);
					v181 = clt_r(v96, v179);
					v182 = and_r(v105, v181);
					v183 = any(&v182);
					if v183 {
						i571b7b7f46ea3813(cx, fp.wrapping_add(64000), v182, v108, v120, splat64(v128 as u64), v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = clt_r(v96, mul_r(v158, add_r(v160, splat(1u32 as u32))));
				v192 = and_r(v105, v191);
				v193 = any(&v192);
				if v193 {
					i3e431f980d0093af(cx, fp.wrapping_add(64000), v192, splat64(v128 as u64), v137, v152, v151, v96);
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

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43592a4cc816d5b6(cx: Cx) {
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
	i033d1a9b65abfa4e(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_pv_waits_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i438810ed0fa1f2d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<4>, a7: R<2>, a8: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v78: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v100: R<2>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v104: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v141: u32;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: u32;
	'b5: {
		v4 = k;
		v21 = (l64(a0)[first(&v4) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = (l64(a1)[first(&v4) & 7] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v4) & 7] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v4) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v4, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i81a5f757b1009c40(cx, fp.wrapping_add(12800), v4, a0, a1, a2, a3, a4, a5);
			v43 = i4acf0664672a4745(cx, fp.wrapping_add(12800), v4, a0, a1, a2, v42);
			v45 = ceq_r(v43, R([vdupq_n_u32(0); 2]));
			v46 = and_r(v4, v45);
			v47 = bic_r(v4, v46);
			v48 = any(&v47);
			if v48 {
				v54 = i11b411027c17c0e0(cx, fp.wrapping_add(12800), v47, a0, a1, a2, v42);
				v58 = lda_u32_o(add64(a1, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
				(v61, v62, v63, v64) = (v47, 0u32, v46, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v65 = any(&v61);
						if v65 {
							v73 = clt_r(splat(v62 as u32), v58);
							v74 = and_r(v61, v73);
							v75 = any(&v74);
							if v75 {
								'b15: {
									v78 = add_r(v54, splat(56u32 as u32));
									v83 = lda_u64(add64(a1, cat_w(add_r(v78, splat(8u32.wrapping_mul(v62) as u32)), R([vdupq_n_u32(0); 2]))), v74);
									v84 = id5de4cdd8c4f9c18(cx, fp.wrapping_add(12800), v74, a1, a7, a8, v83);
									v86 = cne_r(v84, splat(4294967295u32 as u32));
									v87 = and_r(v74, v86);
									v88 = bic_r(v74, v87);
									v89 = bic_r(v88, v63);
									v90 = any(&v89);
									if v90 {
										(v100, v101, v102, v103) = (v89, 0u32, v64, v63);
										'l14: loop {
											v104 = any(&v100);
											if v104 {
												v107 = lda_u32(add64(a2, splat64(48u64 as u64)), v100);
												v109 = clt_r(splat(v101 as u32), v107);
												v110 = and_r(v100, v109);
												v111 = any(&v110);
												if v111 {
													'b24: {
														v114 = cne_r(splat(v101 as u32), a5);
														v115 = (v101 as u64);
														v119 = and_r(v114, eq64(and_r(shr64(a6, (v115 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v120 = v119;
														v121 = and_r(v110, v120);
														v122 = any(&v121);
														if v122 {
															v125 = i81a5f757b1009c40(cx, fp.wrapping_add(12800), v121, a0, a1, a2, a3, a4, splat(v101 as u32));
															v126 = iaae5b86f3b74efc6(cx, fp.wrapping_add(12800), v121, a0, a1, a2, v125, v83);
															v127 = bsl_r(v121, v126, v119);
															v130 = v127;
															break 'b24;
														} else {
															v130 = v119;
															break 'b24;
														}
													}
													v131 = v130;
													v132 = and_r(v110, v131);
													v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v102);
													v134 = orr_r(v103, v132);
													v135 = bic_r(v110, v134);
													v136 = any(&v135);
													if v136 {
														v138 = v101.wrapping_add(1u32);
														(v100, v101, v102, v103) = (v135, v138, v133, v134);
														continue 'l14;
													} else {
														(v95, v96) = (v134, v133);
														break 'b15;
													}
												} else {
													(v95, v96) = (v103, v102);
													break 'b15;
												}
											} else {
												(v95, v96) = (v103, v102);
												break 'b15;
											}
										}
									} else {
										(v95, v96) = (v63, v64);
										break 'b15;
									}
								}
								v97 = bic_r(v74, v95);
								v98 = any(&v97);
								if v98 {
									v141 = v62.wrapping_add(1u32);
									(v61, v62, v63, v64) = (v97, v141, v95, v96);
									continue 'l6;
								} else {
									(v67, v68) = (v95, v96);
									break 'b11;
								}
							} else {
								(v67, v68) = (v63, v64);
								break 'b11;
							}
						} else {
							(v67, v68) = (v63, v64);
							break 'b11;
						}
					}
					v69 = bic_r(v47, v67);
					v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v68);
					v52 = v70;
					break 'b5;
				}
			} else {
				v52 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v50 = i3b23c4abf1452c6d(cx, fp.wrapping_add(0), v4, v21, v25, v30, v35, a4, a5, a6, a7, a8);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43b9121917620676(cx: Cx) {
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
	i8d1b56c104c36d09(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xhash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43cc4489748c2ccb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v47: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v53: u32;
	'b4: {
		v1 = k;
		v21 = (2654435769u32 ^ a10);
		if ((0u32 < a9)) {
			(v24, v25) = (0u32, v21);
			'l3: loop {
				v26 = (fp as u64).wrapping_add(20736);
				v27 = (fp as u64).wrapping_add(58368);
				i3cee92d6141edc40(cx, fp.wrapping_add(30720), v1, a0, a1, a2, a3, a4, a5, a6, v26.wrapping_sub(v27));
				v34 = i59ddff4f67d09d67(cx, fp.wrapping_add(30720), v1, v26, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v24)))));
				v35 = v34;
				v37 = (words2((lo::<2, 4>(v35)))[first(&v1) & 7] as u32);
				v39 = ((v25 ^ v37)).wrapping_mul(2246822519u32);
				v42 = (words2((lo::<2, 4>(shr64(v35, (32u64 as u32) % 64))))[first(&v1) & 7] as u32);
				v44 = ((v39 ^ v42)).wrapping_mul(3266489917u32);
				v45 = any(&v1);
				if v45 {
					v53 = v24.wrapping_add(1u32);
					if v45 {
						if ((v53 < a9)) {
							(v24, v25) = (v53, v44);
							continue 'l3;
						} else {
							v47 = v44;
							break 'b4;
						}
					} else {
						v47 = v44;
						break 'b4;
					}
				} else {
					v47 = v44;
					break 'b4;
				}
			}
		} else {
			v47 = v21;
			break 'b4;
		}
	}
	return ((v47 ^ v47.wrapping_shr(15u32 as u32)));
}

/// `ch_ctx_var`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43dc0eb32ed09596(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v29: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v31: R<2>;
	let mut v55: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v20 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			(v26, v27, v28) = (v0, 0u32, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v48 = clt_r(splat(v27 as u32), a2);
						v49 = and_r(v26, v48);
						v50 = any(&v49);
						if v50 {
							v55 = bsl_r(v49, and_r(v28, sub_r(v28, splat(1u32 as u32))), v28);
							if v50 {
								v58 = v27.wrapping_add(1u32);
								(v26, v27, v28) = (v49, v58, v55);
								continue 'l3;
							} else {
								v31 = v55;
								break 'b9;
							}
						} else {
							v31 = v28;
							break 'b9;
						}
					} else {
						v31 = v28;
						break 'b9;
					}
				}
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = bic_r(v0, v33);
				v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(and_r(v31, sub_r(splat(0u32 as u32), v31)).0[r]); r += 1; } R(_o) };
				v39 = bsl_r(v34, sub_r(splat(31u32 as u32), v37), splat(32u32 as u32));
				v40 = add_r(a1, splat(56u32 as u32));
				v45 = lda_u64_o(add64(a0, cat_w(add_r(v40, mul_r(splat(8u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v0);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i878686940ef59d7c(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

