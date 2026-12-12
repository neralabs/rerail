//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `state_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabacb4957ef3a7dc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v31: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v101: u64;
	let mut v75: R<2>;
	let mut v102: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0u64;
	v16 = 0u32;
	v17 = false;
	(v19, v20, v21, v22, v23, v24, v25, v26) = (v1, a1, 0u32, splat64(v15 as u64), splat(v16 as u32), splat(if v17 { u32::MAX } else { 0 }), splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v27 = any(&v19);
			if v27 {
				v34 = cne_r(v20, splat(4294967295u32 as u32));
				v37 = and_r(v34, splat(if ((v21 < 65u32)) { u32::MAX } else { 0 }));
				v38 = and_r(v19, v37);
				v39 = any(&v38);
				if v39 {
					'b9: {
						v42 = fla((fp as u64).wrapping_add(7168), 80);
						v43 = (l64(a0)[first(&v38) & 15] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v38, v45);
						v47 = any(&v46);
						if v47 {
							v50 = (fp as u64).wrapping_add(7168);
							v51 = (fp as u64).wrapping_add(22016);
							i23d9d4a003f669ea(cx, fp.wrapping_add(13312), v38, a0, v20, v50.wrapping_sub(v51));
							break 'b9;
						} else {
							v55 = (fp as u64).wrapping_add(7168);
							v56 = (fp as u64).wrapping_add(22016);
							i66d9b3ba0075fbd4(cx, fp.wrapping_add(13312), v38, v43, v20, v55.wrapping_sub(v56));
							break 'b9;
						}
					}
					'b14: {
						v61 = ld_u64(((fp as u64).wrapping_add(7168).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v63 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v65 = cne_r(ld_u8(((fp as u64).wrapping_add(7168).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v66 = bsl_w(v38, v61, v22);
						v67 = bsl_r(v38, v63, v23);
						v68 = bsl_r(v38, v65, v24);
						v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
						v71 = and_r(v38, v70);
						v72 = any(&v71);
						if v72 {
							'b15: {
								v74 = fla((fp as u64).wrapping_add(12288), 4);
								v101 = (fp as u64).wrapping_add(12288);
								v75 = fla((fp as u64).wrapping_add(12544), 4);
								v102 = (fp as u64).wrapping_add(12544);
								v76 = i4e58d07f6e2d3b74(cx, fp.wrapping_add(13312), v71, v42, a2, v101, v102);
								v77 = v76;
								v78 = and_r(v71, v77);
								v79 = any(&v78);
								if v79 {
									v88 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v89 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v90 = ia828c0ba2f5673d3(cx, fp.wrapping_add(13312), v78, v66, v88, v89, a3, a4);
									v91 = bsl_r(v78, v90, v76);
									v94 = v91;
									break 'b15;
								} else {
									v94 = v76;
									break 'b15;
								}
							}
							v95 = bsl_r(v71, v94, v25);
							v96 = orr_r(v26, v71);
							(v82, v83) = (v96, v95);
							break 'b14;
						} else {
							(v82, v83) = (v26, v25);
							break 'b14;
						}
					}
					v84 = bic_r(v38, v82);
					v85 = bsl_r(v84, v67, v20);
					v86 = any(&v84);
					if v86 {
						v98 = v21.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25, v26) = (v84, v85, v98, v66, v67, v68, v83, v82);
						continue 'l1;
					} else {
						(v29, v30) = (v82, v83);
						break 'b6;
					}
				} else {
					(v29, v30) = (v26, v25);
					break 'b6;
				}
			} else {
				(v29, v30) = (v26, v25);
				break 'b6;
			}
		}
		v31 = bic_r(v1, v29);
		return bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
	}
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabb5424f9a315e38(cx: Cx) {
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
	i939ab0a006b5da02(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_agg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabdb0f76460105df(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ceq_r(a3, splat(4294967294u32 as u32));
				v29 = orr_r(v27, ceq_r(a3, splat(4294967295u32 as u32)));
				v30 = v29;
				v31 = bic_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i42bc4117b4b12672(cx, fp.wrapping_add(9728), v31, a0, a1, a3);
					v40 = bsl_r(v31, ceq_r(v38, R([vdupq_n_u32(0); 1])), v29);
					v43 = v40;
					break 'b6;
				} else {
					v43 = v29;
					break 'b6;
				}
			}
			v44 = v43;
			v45 = and_r(v0, v44);
			v46 = bic_r(v0, v45);
			v47 = any(&v46);
			if v47 {
				v50 = lda_u32(add64(a2, splat64(36u64 as u64)), v46);
				v52 = lda_u32(add64(a2, splat64(40u64 as u64)), v46);
				v54 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v46);
				v55 = i5ecb93a46c5c2c04(cx, fp.wrapping_add(17408), v46, a0, v54, a3, splat(2u32 as u32));
				v56 = i59bcd4f44138ed6a(cx, fp.wrapping_add(9728), v46, a1, v50, v52, v55);
				v57 = bsl_r(v46, v56, splat(4294967295u32 as u32));
				v36 = v57;
				break 'b5;
			} else {
				v36 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v34 = id4f629bdbddf0b8e(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabeaf93ca5105f77(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
							(v49, v50, v51, v52) = (v37, 0u32, v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(splat(v50 as u32), v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, splat(4u32.wrapping_mul(v50) as u32));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 1]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 1]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 1]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v122 = v50.wrapping_add(1u32);
												(v49, v50, v51, v52) = (v94, v122, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = i80568872cb93b3b2(cx, fp.wrapping_add(0), v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf09e1d3734c4d9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(45568);
	i9698089b3dd3cd53(cx, fp.wrapping_add(28672), v10, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v10) & 15] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = iaa5f307f01ec3341(cx, fp.wrapping_add(28672), v10, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = id1ba8af78dbc54b1(cx, fp.wrapping_add(28672), v10, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v10, v105);
			v107 = bic_r(v10, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v111 = (((v72.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v112 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v107, v57, v111);
					v114 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v115 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v107, v57, v114);
					v117 = (((v112.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v119 = (((v75.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
					if ((v119 != 0u64)) {
						v124 = 336u32.wrapping_add(4488u32.wrapping_mul(v117));
						v126 = add_r(splat(v124 as u32), mul_r(splat(4u32 as u32), v98));
						v129 = ldg_u32_o((0u64.wrapping_add((v115 as u64))) as *const u8, ix_on(v107, v126), 1);
						v132 = v129;
						break 'b12;
					} else {
						v132 = v98;
						break 'b12;
					}
				}
				v133 = (fp as u64).wrapping_add(20992);
				v134 = (fp as u64).wrapping_add(44032);
				i1f5b58af8a09492e(cx, fp.wrapping_add(28672), v107, v57, v75, v133.wrapping_sub(v134));
				v137 = fla((fp as u64).wrapping_add(20992), 216);
				v138 = (l64(v137)[first(&v107) & 15] as u64);
				core::ptr::copy((v138 as u64) as *const u8, (v133 as u64) as *mut u8, 216);
				v141 = (((v72.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v142 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v107, v57, v141);
				v144 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v107, v57, v144);
				v147 = (((v75.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				idaeac58fe40ed3ca(cx, fp.wrapping_add(28672), v107, v133, v112, v115, v142, v145, v132, v147);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_xv`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf2bb1a8673c51e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v14: i64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
		v31 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v0, v28), 1);
		v33 = ceq_r(v31, splat(1u32 as u32));
		v34 = and_r(v0, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i6abc62850c9484ef(cx, fp.wrapping_add(11264), v34, a0, a1, a3);
			v38 = i7f685377f33458e4(cx, fp.wrapping_add(11264), v34, a0, v18, v20, v22, v24, v37);
			(v41, v42) = (v34, v38);
			break 'b3;
		} else {
			(v41, v42) = (v5, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b6: {
		v43 = bic_r(v0, v41);
		v44 = any(&v43);
		if v44 {
			v46 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(11264), v43, a0, a1, v28);
			v47 = bsl_w(v43, v46, v42);
			v50 = v47;
			break 'b6;
		} else {
			v50 = v42;
			break 'b6;
		}
	}
	return v50;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabfd6a06fe9af885(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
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
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v65: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v67: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v69: R<1>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	'b4: {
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
			v56 = eor_r(splat(2654435769u32 as u32), a9);
			(v62, v63, v64) = (v1, 0u32, v56);
			'l3: loop {
				'b9: {
					v65 = any(&v62);
					if v65 {
						v74 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
						v75 = i0438ce75fe76a317(cx, fp.wrapping_add(11776), v62, a1, a8);
						v76 = v75;
						v77 = bic_r(v62, v76);
						v81 = clt_r(splat(v63 as u32), sub_r(v74, bsl_r(v77, splat(0u32 as u32), splat(1u32 as u32))));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							'b12: {
								v86 = fla((fp as u64).wrapping_add(20224), 296);
								v87 = (l64(a0)[first(&v82) & 15] as u64);
								v89 = eq64(a0, splat64(v87 as u64));
								v90 = bic_r(v82, v89);
								v91 = (l64(a1)[first(&v82) & 15] as u64);
								v93 = eq64(a1, splat64(v91 as u64));
								v94 = bic_r(v82, v93);
								v95 = orr_r(v90, v94);
								v96 = (l64(a2)[first(&v82) & 15] as u64);
								v98 = eq64(a2, splat64(v96 as u64));
								v99 = bic_r(v82, v98);
								v100 = orr_r(v95, v99);
								v101 = (l64(a3)[first(&v82) & 15] as u64);
								v103 = eq64(a3, splat64(v101 as u64));
								v104 = bic_r(v82, v103);
								v105 = orr_r(v100, v104);
								v106 = (l64(a4)[first(&v82) & 15] as u64);
								v108 = eq64(a4, splat64(v106 as u64));
								v109 = bic_r(v82, v108);
								v110 = orr_r(v105, v109);
								v111 = (l64(a5)[first(&v82) & 15] as u64);
								v113 = eq64(a5, splat64(v111 as u64));
								v114 = bic_r(v82, v113);
								v115 = orr_r(v110, v114);
								v116 = (l64(a6)[first(&v82) & 15] as u64);
								v118 = eq64(a6, splat64(v116 as u64));
								v119 = bic_r(v82, v118);
								v120 = orr_r(v115, v119);
								v121 = any(&v120);
								if v121 {
									v124 = (fp as u64).wrapping_add(20224);
									v125 = (fp as u64).wrapping_add(57856);
									i5f167de1a071cac1(cx, fp.wrapping_add(30208), v82, a0, a1, a2, a3, a4, a5, a6, v124.wrapping_sub(v125));
									break 'b12;
								} else {
									v129 = (fp as u64).wrapping_add(20224);
									v130 = (fp as u64).wrapping_add(57856);
									ie01c505effd3bd5d(cx, fp.wrapping_add(30208), v82, v87, v91, v96, v101, v106, v111, v116, v129.wrapping_sub(v130));
									break 'b12;
								}
							}
							v138 = i58319dbf3d08b281(cx, fp.wrapping_add(30208), v82, v86, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v63))) as u32)));
							v139 = v138;
							v143 = bsl_r(v82, mul_r(eor_r(v64, (lo::<1, 2>(v139))), splat(2246822519u32 as u32)), v64);
							v148 = bsl_r(v82, mul_r(eor_r(v143, (lo::<1, 2>(shr64(v139, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v64);
							if v83 {
								v150 = v63.wrapping_add(1u32);
								(v62, v63, v64) = (v82, v150, v148);
								continue 'l3;
							} else {
								v67 = v148;
								break 'b9;
							}
						} else {
							v67 = v64;
							break 'b9;
						}
					} else {
						v67 = v64;
						break 'b9;
					}
				}
				v69 = eor_r(v67, R([{ let r = 0usize; vshlq_u32(v67.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
				v60 = v69;
				break 'b4;
			}
		} else {
			v58 = i8944a1576d0a6d50(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9);
			v60 = v58;
			break 'b4;
		}
	}
	return v60;
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0002aa266c01de(cx: Cx) {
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
	ied0d352a5b669174(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0d649ac4e197c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v60: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(57856);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(37888), v2, a0, a1, a2, false, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i69bb0c54529c180e(cx, fp.wrapping_add(37888), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(21248);
		v25 = (fp as u64).wrapping_add(40960);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(37888), v2, v23, v20, v24.wrapping_sub(v25));
		v28 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = i69bb0c54529c180e(cx, fp.wrapping_add(37888), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(37888);
		core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v39 = (((v30 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (fp as u64).wrapping_add(25600);
				v43 = (fp as u64).wrapping_add(47616);
				icdfed237f59a7203(cx, fp.wrapping_add(37888), v2, v13, v42.wrapping_sub(v43));
				v46 = (((v42 as u64)) as *const u32).read_unaligned();
				v47 = (fp as u64).wrapping_add(26368);
				icdfed237f59a7203(cx, fp.wrapping_add(37888), v2, v13, v47.wrapping_sub(v43));
				v51 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v52 = v46.wrapping_add(v51);
				core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
				v54 = (((v30 as u64)) as *const u64).read_unaligned();
				v56 = (((v54.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v57 = v52.wrapping_mul(v56);
				if ((v41 > v57)) {
					v64 = v41;
					break 'b6;
				} else {
					v64 = v57;
					break 'b6;
				}
			}
			'b9: {
				v65 = (fp as u64).wrapping_add(27136);
				icdfed237f59a7203(cx, fp.wrapping_add(37888), v2, v13, v65.wrapping_sub(v43));
				v68 = (((v65 as u64)) as *const u32).read_unaligned();
				v69 = (fp as u64).wrapping_add(27904);
				v70 = (fp as u64).wrapping_add(62976);
				icff8a4d7159daa91(cx, fp.wrapping_add(37888), v2, v13, v29, v69.wrapping_sub(v70));
				v74 = (((v69.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				v76 = v68.wrapping_mul(v74.wrapping_add(1u32));
				if ((v64 > v76)) {
					v81 = v64;
					break 'b9;
				} else {
					v81 = v76;
					break 'b9;
				}
			}
			v82 = ibd5740c6bc4ee988(cx, fp.wrapping_add(37888), v2, v18);
			core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v84 = (((v30 as u64)) as *const u64).read_unaligned();
			v86 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v87 = v82.wrapping_mul(v86);
			if ((v81 > v87)) {
				v60 = v81;
				break 'b3;
			} else {
				v60 = v87;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac13402065a0247c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 15] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i87057725da760e23(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i4525387679c4c74f(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac434ff3c88a1dfd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i15829521bda4b574(cx, fp.wrapping_add(0), v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac4a5f634e48a1c8(cx: Cx) {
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
	i7725f3f820601e20(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac62bb4eb6118f01(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = iedfe49ad97ed407a(cx, fp.wrapping_add(3072), v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `wv_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac6d8e3d722b7e61(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i47f8ed65b463d23b(cx, fp.wrapping_add(1536), v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32_o(add64(add64(a0, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac960e2bf9b9282e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = ibbf125c47b773e25(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iace04f1c506bfa1f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v23: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v63: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v82: u32;
	let mut v84: bool;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: bool;
	let mut v104: bool;
	let mut v109: u32;
	let mut v113: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v120: i32;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v161: bool;
	let mut v141: R<2>;
	let mut v533: u64;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v534: u64;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v154: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v215: u64;
	let mut v198: u32;
	let mut v227: u32;
	let mut v230: u32;
	let mut v220: u32;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v200: R<1>;
	let mut v212: R<1>;
	let mut v232: u64;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v203: u32;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v234: u32;
	let mut v237: u32;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v535: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v371: u32;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v396: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v375: R<2>;
	let mut v536: u64;
	let mut v377: R<2>;
	let mut v379: u32;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v386: u32;
	let mut v387: bool;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v398: u32;
	let mut v399: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: u64;
	let mut v279: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v414: u32;
	let mut v416: u32;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v424: R<1>;
	let mut v302: u32;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: u64;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: u64;
	let mut v435: u64;
	let mut v438: R<1>;
	let mut v439: u64;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: u64;
	let mut v332: u32;
	let mut v363: u32;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v335: u32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: u64;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v495: u32;
	let mut v497: u32;
	let mut v498: R<2>;
	let mut v515: u64;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v525: u32;
	'b5: {
		v3 = k;
		v23 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (fp as u64).wrapping_add(7940);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v45 as u64) as *mut u8, 0, 8);
		v48 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48 as u32)));
		v51 = (fp as u64).wrapping_add(8452);
		v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v51 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v56 = (((v40 as u64)) as *const u32).read_unaligned();
		v57 = (v56 != 4294967295u32);
		if v57 {
			v59 = (!a2);
			if v59 {
				v62 = v59;
				break 'b5;
			} else {
				v66 = (((v51 as u64)) as *const u32).read_unaligned();
				v67 = (v66 != 4294967295u32);
				v62 = v67;
				break 'b5;
			}
		} else {
			v62 = v57;
			break 'b5;
		}
	}
	'b8: {
		v63 = (a5 != 0u64);
		if v63 {
			v69 = (((v51 as u64)) as *const u32).read_unaligned();
			v70 = (v69 != 4294967295u32);
			v73 = v70;
			break 'b8;
		} else {
			v73 = v63;
			break 'b8;
		}
	}
	'b11: {
		v74 = (fp as u64).wrapping_add(9472);
		v75 = (fp as u64).wrapping_add(31232);
		i78cb280c33645611(cx, fp.wrapping_add(18944), v3, a0, v35, v74.wrapping_sub(v75));
		v78 = fla((fp as u64).wrapping_add(9472), 24);
		v79 = (l64(v78)[first(&v3) & 15] as u64);
		core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 24);
		v82 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v84 = ((((v74.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v85 = (fp as u64).wrapping_add(11008);
		i78cb280c33645611(cx, fp.wrapping_add(18944), v3, a0, v45, v85.wrapping_sub(v75));
		v88 = fla((fp as u64).wrapping_add(11008), 24);
		v89 = (l64(v88)[first(&v3) & 15] as u64);
		core::ptr::copy((v89 as u64) as *const u8, (v85 as u64) as *mut u8, 24);
		v92 = (((v85.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v62 {
			v96 = v82;
			break 'b11;
		} else {
			v96 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v73 {
				v100 = v73;
				break 'b16;
			} else {
				if v62 {
					v104 = (!v84);
					v100 = v104;
					break 'b16;
				} else {
					v100 = v62;
					break 'b16;
				}
			}
		} else {
			v100 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v100 {
			v109 = v92;
			break 'b21;
		} else {
			v109 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v62 {
			v113 = a2;
			break 'b24;
		} else {
			v113 = v62;
			break 'b24;
		}
	}
	'b27: {
		if v113 {
			v115 = (!v84);
			v118 = v115;
			break 'b27;
		} else {
			v118 = v113;
			break 'b27;
		}
	}
	v120 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v121 = (v120 as u32);
	(v123, v124, v125) = (v3, a6, splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v126 = any(&v123);
			if v126 {
				v129 = clt_r(v124, splat(v96 as u32));
				v130 = and_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b38: {
						v134 = ia4e76ad80b813211(cx, fp.wrapping_add(18944), v130, a0, v74, v124);
						v135 = cne_r(v134, splat(4294967295u32 as u32));
						v136 = v135;
						v137 = and_r(v130, v136);
						v138 = any(&v137);
						if v138 {
							v141 = fla((fp as u64).wrapping_add(14336), 4);
							v533 = (fp as u64).wrapping_add(14336);
							v142 = i6fa210b9585e8234(cx, fp.wrapping_add(18944), v137, splat64(a0 as u64), a1, a2, v134, v533);
							v144 = bsl_r(v137, cne_r(v142, splat((0i64 as i32) as u32)), v135);
							v147 = v144;
							break 'b38;
						} else {
							v147 = v135;
							break 'b38;
						}
					}
					v148 = v147;
					v149 = bic_r(v130, v148);
					v152 = bsl_r(v130, add_r(v125, bsl_r(v149, splat(0u32 as u32), splat(1u32 as u32))), v125);
					if v131 {
						v154 = add_r(v124, splat(a7 as u32));
						(v123, v124, v125) = (v130, v154, v152);
						continue 'l28;
					} else {
						(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v152);
						break 'b33;
					}
				} else {
					(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v125);
					break 'b33;
				}
			} else {
				(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v125);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v161 = any(&v157);
				if v161 {
					v173 = clt_r(v158, splat(v109 as u32));
					v174 = and_r(v157, v173);
					v175 = any(&v174);
					if v175 {
						'b50: {
							v179 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v180 = fla((fp as u64).wrapping_add(14336), 4);
							v534 = (fp as u64).wrapping_add(14336);
							v181 = i1051ded372eee693(cx, fp.wrapping_add(18944), v174, splat64(a0 as u64), splat64(v85 as u64), splat64(v45 as u64), v179, v158, v534);
							v185 = ceq_r(v181, splat((0i64 as i32) as u32));
							v186 = and_r(v174, v185);
							v187 = bic_r(v174, v186);
							v188 = any(&v187);
							if v188 {
								'b54: {
									if v73 {
										v198 = 1u32;
										break 'b54;
									} else {
										v198 = 0u32;
										break 'b54;
									}
								}
								v200 = bsl_r(v187, add_r(v159, splat(v198 as u32)), v159);
								if v118 {
									v203 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v205 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v206 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v207 = ib6874ee163a2eef9(cx, fp.wrapping_add(18944), v187, a0, v35, v203, v205, v206, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v121);
									v209 = bsl_r(v187, add_r(v160, v207), v160);
									(v193, v194) = (v200, v209);
									break 'b50;
								} else {
									(v193, v194) = (v200, v160);
									break 'b50;
								}
							} else {
								(v193, v194) = (v159, v160);
								break 'b50;
							}
						}
						if v175 {
							v212 = add_r(v158, splat(a7 as u32));
							(v157, v158, v159, v160) = (v174, v212, v193, v194);
							continue 'l33;
						} else {
							(v163, v164) = (v194, v193);
							break 'b41;
						}
					} else {
						(v163, v164) = (v160, v159);
						break 'b41;
					}
				} else {
					(v163, v164) = (v160, v159);
					break 'b41;
				}
			}
			'b53: {
				v165 = i5c351b337da47a6e(cx, fp.wrapping_add(18944), v3, v163, a6, a7, a8);
				v166 = i5c351b337da47a6e(cx, fp.wrapping_add(18944), v3, v164, a6, a7, a8);
				v168 = ceq_r(a6, splat(0u32 as u32));
				v169 = and_r(v3, v168);
				v170 = any(&v169);
				if v170 {
					'b57: {
						v215 = a9.wrapping_add(0u64);
						if v62 {
							v227 = i79f59714e2938714(cx, fp.wrapping_add(18944), v169, a3, v165);
							v230 = v227;
							break 'b57;
						} else {
							v230 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v215 as u64)) as *mut u32).write_unaligned(v230);
						v232 = a9.wrapping_add(4u64);
						if v73 {
							v234 = i79f59714e2938714(cx, fp.wrapping_add(18944), v169, a5, v166);
							v237 = v234;
							break 'b66;
						} else {
							v237 = 4294967295u32;
							break 'b66;
						}
					}
					(((v232 as u64)) as *mut u32).write_unaligned(v237);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v220 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v221 = fla((fp as u64).wrapping_add(14336), 4);
				v223 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v223 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if ((0u32 < v96)) {
					(v240, v241, v242) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v243 = add_r(splat(v240 as u32), a6);
							v244 = fla((fp as u64).wrapping_add(15872), 4);
							v535 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v247 = clt_r(v243, splat(v96 as u32));
							v248 = and_r(v3, v247);
							v249 = bic_r(v3, v247);
							v250 = any(&v248);
							if v250 {
								v258 = ia4e76ad80b813211(cx, fp.wrapping_add(18944), v248, a0, v74, v243);
								v261 = v258;
								break 'b71;
							} else {
								v261 = splat(v23 as u32);
								break 'b71;
							}
						}
						'b78: {
							v262 = bsl_r(v249, splat(4294967295u32 as u32), v261);
							v264 = cne_r(v262, splat(4294967295u32 as u32));
							v265 = and_r(v3, v264);
							v266 = bic_r(v3, v264);
							v267 = any(&v265);
							if v267 {
								v269 = i6fa210b9585e8234(cx, fp.wrapping_add(18944), v265, splat64(a0 as u64), a1, a2, v262, v535);
								v272 = v269;
								break 'b78;
							} else {
								v272 = splat(v29 as u32);
								break 'b78;
							}
						}
						'b86: {
							v273 = bsl_r(v266, splat((0i64 as i32) as u32), v272);
							v274 = cne_r(v273, splat((0i64 as i32) as u32));
							v275 = v274;
							v276 = bic_r(v3, v275);
							v277 = bsl_r(v276, splat(0u32 as u32), splat(1u32 as u32));
							v278 = (fp as u64).wrapping_add(16640);
							v279 = (fp as u64).wrapping_add(22016);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(18944), v3, v277, a6, a7, a8, v278.wrapping_sub(v279));
							v285 = and_r(v274, ceq_r(v273, splat(v121 as u32)));
							v286 = bic_r(v3, v285);
							v287 = bsl_r(v286, splat(0u32 as u32), splat(1u32 as u32));
							v288 = (fp as u64).wrapping_add(17152);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(18944), v3, v287, a6, a7, a8, v288.wrapping_sub(v279));
							v293 = and_r(v274, splat(if ((v220 != 4294967295u32)) { u32::MAX } else { 0 }));
							v294 = and_r(v3, v293);
							v295 = any(&v294);
							if v295 {
								'b90: {
									if v295 {
										v325 = a1.wrapping_add(32u64);
										v326 = (((v325 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v326)) {
											v302 = 0u32;
											'l95: loop {
												v303 = add_r(splat(v220 as u32), v241);
												v304 = fla((fp as u64).wrapping_add(16640), 8);
												v305 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v306 = add_r(v303, v305);
												v307 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
												v308 = i5784cd38968006d9(cx, fp.wrapping_add(18944), v294, a0, v307, v262, splat(v302 as u32));
												i7db6c7ec90f618bf(cx, fp.wrapping_add(18944), v294, a3, v306, splat(v302 as u32), v308);
												if v295 {
													v332 = v302.wrapping_add(1u32);
													if v295 {
														v335 = (((v325 as u64)) as *const u32).read_unaligned();
														if ((v332 < v335)) {
															v302 = v332;
															continue 'l95;
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												} else {
													break 'b90;
												}
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v311 = add_r(splat(v220 as u32), v241);
								v312 = fla((fp as u64).wrapping_add(16640), 8);
								v313 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v314 = add_r(v311, v313);
								v316 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a3 as u64), add64(splat64(v316 as u64), mul64(splat64(4u64 as u64), cat_w(v314, R([vdupq_n_u32(0); 1]))))), v294, v273);
								i75e9ca50dd6c4d39(cx, fp.wrapping_add(20480), v294, a3, v314, v273);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v299 = and_r(v3, v285);
							v300 = any(&v299);
							if v300 {
								v341 = fla((fp as u64).wrapping_add(17152), 8);
								v342 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v343 = add_r(v242, v342);
								v344 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v346 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v347 = i5784cd38968006d9(cx, fp.wrapping_add(18944), v299, a0, v344, v262, splat(v346 as u32));
								v349 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v343));
								{ let i = words1(v349); stj_u64(v299, v347, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v355 = fla((fp as u64).wrapping_add(16644), 8);
						v356 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v357 = add_r(v241, v356);
						v358 = fla((fp as u64).wrapping_add(17156), 8);
						v359 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v360 = add_r(v242, v359);
						v361 = any(&v3);
						if v361 {
							v363 = v240.wrapping_add(a7);
							if v361 {
								if ((v363 < v96)) {
									(v240, v241, v242) = (v363, v357, v360);
									continue 'l64;
								} else {
									(v252, v253) = (v357, v360);
									break 'b65;
								}
							} else {
								(v252, v253) = (v357, v360);
								break 'b65;
							}
						} else {
							(v252, v253) = (v357, v360);
							break 'b65;
						}
					}
				} else {
					(v252, v253) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v109)) {
					(v371, v372, v373, v374) = (0u32, splat(0u32 as u32), v252, v253);
					'l72: loop {
						'b79: {
							v375 = fla((fp as u64).wrapping_add(15616), 4);
							v536 = (fp as u64).wrapping_add(15616);
							{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
							v377 = fla((fp as u64).wrapping_add(15872), 4);
							v379 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v381 = i1051ded372eee693(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), splat64(v85 as u64), splat64(v45 as u64), v379, add_r(splat(v371 as u32), a6), v536);
							{ let v = v381; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v383 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v384 = ceq_r(v383, splat((1i64 as i32) as u32));
							v386 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v387 = (v386 != 0u32);
							v388 = and_r(v384, splat(1));
							v391 = cne_r(v388, splat(((v387 as i32)) as u32));
							v392 = bic_r(v3, v391);
							v394 = bsl_r(v392, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v118 {
								v403 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v404 = cne_r(v403, splat((0i64 as i32) as u32));
								v407 = v404;
								break 'b79;
							} else {
								v407 = splat(if v118 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v408 = v407;
							v409 = and_r(v3, v408);
							v410 = bic_r(v3, v408);
							v411 = any(&v409);
							if v411 {
								v414 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v416 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v417 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								v419 = ib6874ee163a2eef9(cx, fp.wrapping_add(18944), v409, a0, v35, v414, v416, v417, v394, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v121);
								v422 = v419;
								break 'b87;
							} else {
								v422 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v424 = bsl_r(v410, splat(0u32 as u32), v422);
							if v73 {
								v426 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v427 = cne_r(v426, splat((0i64 as i32) as u32));
								v430 = v427;
								break 'b97;
							} else {
								v430 = splat(if v73 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v431 = v430;
							v432 = bic_r(v3, v431);
							v433 = bsl_r(v432, splat(0u32 as u32), splat(1u32 as u32));
							v434 = (fp as u64).wrapping_add(16640);
							v435 = (fp as u64).wrapping_add(22016);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(18944), v3, v433, a6, a7, a8, v434.wrapping_sub(v435));
							v438 = v424;
							v439 = (fp as u64).wrapping_add(17152);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(18944), v3, v438, a6, a7, a8, v439.wrapping_sub(v435));
							v442 = v394;
							v445 = ceq_r(v442, splat(v121 as u32));
							v446 = bic_r(v3, v445);
							v447 = bsl_r(v446, splat(0u32 as u32), v438);
							v448 = (fp as u64).wrapping_add(17920);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(18944), v3, v447, a6, a7, a8, v448.wrapping_sub(v435));
							if v73 {
								v452 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v453 = cne_r(v452, splat((0i64 as i32) as u32));
								v456 = v453;
								break 'b108;
							} else {
								v456 = splat(if v73 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v457 = v456;
							v458 = and_r(v3, v457);
							v459 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v462 = and_r(v456, cne_r(v459, splat(4294967295u32 as u32)));
							v463 = and_r(v3, v462);
							v464 = any(&v463);
							if v464 {
								v466 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v467 = add_r(v466, v372);
								v468 = fla((fp as u64).wrapping_add(16640), 8);
								v469 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v470 = add_r(v467, v469);
								v471 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								i7db6c7ec90f618bf(cx, fp.wrapping_add(18944), v463, a5, v470, splat(0u32 as u32), v471);
								v473 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v474 = add_r(v473, v372);
								v475 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v476 = add_r(v474, v475);
								v477 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v479 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a5 as u64), add64(splat64(v479 as u64), mul64(splat64(4u64 as u64), cat_w(v476, R([vdupq_n_u32(0); 1]))))), v463, v477);
								i75e9ca50dd6c4d39(cx, fp.wrapping_add(20480), v463, a5, v476, v477);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v490 = cne_r(v438, splat(0u32 as u32));
							v491 = and_r(v3, v490);
							v492 = any(&v491);
							if v492 {
								'b121: {
									v495 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v497 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v498 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									if ((v220 != 4294967295u32)) {
										v515 = a3;
										break 'b121;
									} else {
										v515 = 0u64;
										break 'b121;
									}
								}
								v516 = add_r(splat(v220 as u32), v373);
								v517 = fla((fp as u64).wrapping_add(17152), 8);
								v518 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v519 = add_r(v516, v518);
								v520 = fla((fp as u64).wrapping_add(17920), 8);
								v521 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
								v523 = ib6874ee163a2eef9(cx, fp.wrapping_add(18944), v491, a0, v35, v495, v497, v498, v442, v515, v519, a4, add_r(v374, v521), v121);
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v502 = fla((fp as u64).wrapping_add(16644), 8);
						v503 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v504 = add_r(v372, v503);
						v505 = fla((fp as u64).wrapping_add(17156), 8);
						v506 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v507 = add_r(v373, v506);
						v508 = fla((fp as u64).wrapping_add(17924), 8);
						v509 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
						v510 = add_r(v374, v509);
						v511 = any(&v3);
						if v511 {
							v525 = v371.wrapping_add(a7);
							if v511 {
								if ((v525 < v109)) {
									(v371, v372, v373, v374) = (v525, v504, v507, v510);
									continue 'l72;
								} else {
									v396 = v510;
									break 'b73;
								}
							} else {
								v396 = v510;
								break 'b73;
							}
						} else {
							v396 = v510;
							break 'b73;
						}
					}
				} else {
					v396 = v253;
					break 'b73;
				}
			}
			v398 = (words1(v396)[first(&v3) & 15] as u32);
			v399 = iea48263045f55314(cx, fp.wrapping_add(18944), v3, a4, v398, a6, a7, a8);
			return ;
		}
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacee8bb5823699b2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v131: bool;
	let mut v137: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v146: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v163: u64;
	let mut v164: u32;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v203: R<1>;
	let mut v199: bool;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v231: R<1>;
	let mut v232: u64;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v211: u64;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v219: R<1>;
	let mut v236: bool;
	let mut v304: R<2>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v223: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v316: bool;
	let mut v310: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v345: u64;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v422: R<1>;
	let mut v423: u64;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: u64;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v286: R<2>;
	let mut v365: R<1>;
	let mut v366: u64;
	let mut v405: u32;
	let mut v427: bool;
	let mut v367: bool;
	let mut v406: u64;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v288: u64;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v414: u32;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: i64;
	let mut v379: u64;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v385: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v460: R<2>;
	let mut v461: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v470: R<2>;
	let mut v472: u64;
	'b5: {
		v11 = k;
		v37 = fla((fp as u64).wrapping_add(1280), 24);
		zrob((fp as u64).wrapping_add(1280), &v11, 24);
		stj_u64(v11, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v11, splat(a2 as u32), |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v42 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v11, splat(a3 as u32), |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v44 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v46 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v51, v37);
				v55 = v54;
				i421be426e5ea090f(cx, fp.wrapping_add(4608), v51, a0);
				v57 = i954aa980acc44301(cx, fp.wrapping_add(4608), v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = i5417a2ebf9c0aaa6(cx, fp.wrapping_add(4608), v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words1(v67)[last(&v51)] as u8));
						if v52 {
							v73 = v63.wrapping_add(1u32);
							if v52 {
								if ((v73 < 256u32)) {
									v63 = v73;
									continue 'l6;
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
			}
			'b15: {
				if v52 {
					v81 = 0u32;
					'l14: loop {
						v82 = a0.wrapping_add(336u64);
						v85 = v82.wrapping_add((((v81 as u64)).wrapping_mul(4u64)));
						v86 = i954aa980acc44301(cx, fp.wrapping_add(4608), v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(eor_r(v88, sub64(R([vdupq_n_u32(0); 2]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
						if v52 {
							v107 = v81.wrapping_add(1u32);
							if v52 {
								if ((v107 < 256u32)) {
									v81 = v107;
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
			v96 = i954aa980acc44301(cx, fp.wrapping_add(4608), v51, v37);
			v97 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
			v100 = and_r(v51, v99);
			v101 = orr_r(v50, v100);
			v102 = bic_r(v51, v101);
			v103 = any(&v102);
			if v103 {
				'b30: {
					v116 = ceq_r(v55, splat(0u32 as u32));
					v117 = and_r(v102, v116);
					v118 = bic_r(v102, v116);
					v119 = any(&v117);
					if v119 {
						v123 = lt64(splat64(64u64 as u64), v96);
						v124 = and_r(v117, v123);
						v125 = orr_r(v101, v124);
						v126 = bic_r(v117, v125);
						v127 = any(&v126);
						if v127 {
							(v135, v136) = (v126, 0u32);
							'l31: loop {
								v137 = any(&v135);
								if v137 {
									v141 = lt64(splat64(((v136 as u64)) as u64), v96);
									v142 = and_r(v135, v141);
									v143 = any(&v142);
									if v143 {
										v146 = a0.wrapping_add(1360u64);
										v149 = v146.wrapping_add((((v136 as u64)).wrapping_mul(16u64)));
										v150 = v149.wrapping_add(0u64);
										v151 = i954aa980acc44301(cx, fp.wrapping_add(4608), v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										(((v150 as u64)) as *mut i64).write_unaligned((l64(eor_r(v153, sub64(R([vdupq_n_u32(0); 2]), and_r(v151, splat64(1u64 as u64)))))[last(&v142)] as i64));
										v159 = v149.wrapping_add(8u64);
										v160 = i954aa980acc44301(cx, fp.wrapping_add(4608), v142, v37);
										(((v159 as u64)) as *mut i64).write_unaligned((l64(v160)[last(&v142)] as i64));
										v163 = a0.wrapping_add(16u64);
										v164 = v136.wrapping_add(1u32);
										(((v163 as u64)) as *mut u64).write_unaligned(((v164 as u64)));
										v167 = bic_r(v142, v125);
										v168 = any(&v167);
										if v168 {
											(v135, v136) = (v167, v164);
											continue 'l31;
										} else {
											v130 = v125;
											break 'b30;
										}
									} else {
										v130 = v125;
										break 'b30;
									}
								} else {
									v130 = v125;
									break 'b30;
								}
							}
						} else {
							v130 = v125;
							break 'b30;
						}
					} else {
						v130 = v101;
						break 'b30;
					}
				}
				'b38: {
					v131 = any(&v118);
					if v131 {
						'b43: {
							v174 = ceq_r(v55, splat(1u32 as u32));
							v175 = and_r(v118, v174);
							v176 = bic_r(v118, v174);
							v177 = any(&v175);
							if v177 {
								'b50: {
									v185 = a0.wrapping_add(24u64);
									v186 = i954aa980acc44301(cx, fp.wrapping_add(4608), v175, v37);
									v188 = shr64(v186, (1u64 as u32) % 64);
									(((v185 as u64)) as *mut i64).write_unaligned((l64(eor_r(v188, sub64(R([vdupq_n_u32(0); 2]), and_r(v186, splat64(1u64 as u64)))))[last(&v175)] as i64));
									if ((!a4)) {
										'b54: {
											if v177 {
												(v209, v210) = (v175, 0u32);
												'l53: loop {
													v211 = a0.wrapping_add(2384u64);
													if any(&v209) { (((v211.wrapping_add((((v210 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32); }
													v216 = bic_r(v209, v130);
													v217 = any(&v216);
													if v217 {
														v223 = v210.wrapping_add(1u32);
														if v217 {
															if ((v223 < 4096u32)) {
																(v209, v210) = (v216, v223);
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
										v219 = bic_r(v175, v130);
										v203 = v219;
										break 'b50;
									} else {
										v203 = v175;
										break 'b50;
									}
								}
								v204 = a0.wrapping_add(32u64);
								v205 = a0.wrapping_add(40u64);
								if any(&v203) { (((v205 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v203) { (((v204 as u64)) as *mut u64).write_unaligned(0u64); }
								(v231, v232, v233, v234, v235) = (v203, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l55: loop {
									'b68: {
										v236 = any(&v231);
										if v236 {
											v244 = lt64(splat64(v232 as u64), v96);
											v245 = and_r(v231, v244);
											v246 = any(&v245);
											if v246 {
												'b84: {
													v249 = i954aa980acc44301(cx, fp.wrapping_add(4608), v245, v37);
													v250 = (v232 > 0u64);
													if v250 {
														v254 = bsl_r(v245, eq64(v249, splat64(0u64 as u64)), splat(if v250 { u32::MAX } else { 0 }));
														v257 = v254;
														break 'b84;
													} else {
														v257 = splat(if v250 { u32::MAX } else { 0 });
														break 'b84;
													}
												}
												'b99: {
													v261 = orr_r(v257, ge64(v249, sub64(splat64(4096u64 as u64), v233)));
													v262 = and_r(v245, v261);
													v263 = bsl_r(v262, splat(if false { u32::MAX } else { 0 }), v234);
													v264 = orr_r(v235, v262);
													v265 = bic_r(v245, v264);
													v266 = any(&v265);
													if v266 {
														v269 = bsl_w(v265, add64(v233, v249), v233);
														v270 = i954aa980acc44301(cx, fp.wrapping_add(4608), v265, v37);
														v271 = a0.wrapping_add(2384u64);
														v274 = add64(splat64(v271 as u64), mul64(v269, splat64(4u64 as u64)));
														sta_u32(v274, v265, (lo::<1, 2>(v270)));
														v277 = (((v204 as u64)) as *const u64).read_unaligned();
														(((v204 as u64)) as *mut u64).write_unaligned(v277.wrapping_add(1u64));
														v280 = mul64(v270, v270);
														v281 = (((v205 as u64)) as *const u64).read_unaligned();
														(((v205 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v281 as u64), v280))[last(&v265)] as u64));
														v286 = v269;
														break 'b99;
													} else {
														v286 = v233;
														break 'b99;
													}
												}
												if v266 {
													v288 = v232.wrapping_add(1u64);
													(v231, v232, v233, v234, v235) = (v265, v288, v286, v263, v264);
													continue 'l55;
												} else {
													(v238, v239) = (v264, v263);
													break 'b68;
												}
											} else {
												(v238, v239) = (v235, v234);
												break 'b68;
											}
										} else {
											(v238, v239) = (v235, v234);
											break 'b68;
										}
									}
									v240 = bic_r(v203, v238);
									v241 = any(&v240);
									if v241 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v197, v198) = (v239, v238);
										break 'b43;
									} else {
										(v197, v198) = (v239, v238);
										break 'b43;
									}
								}
							} else {
								(v197, v198) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v199 = any(&v176);
						if v199 {
							'b63: {
								v298 = ceq_r(v55, splat(2u32 as u32));
								v299 = and_r(v176, v298);
								v300 = bic_r(v176, v298);
								v301 = any(&v299);
								if v301 {
									v304 = fla((fp as u64).wrapping_add(2560), 24);
									cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(1280), &v299, 24);
									(v312, v313, v314, v315) = (v299, 0u64, v197, v198);
									'l62: loop {
										'b81: {
											v316 = any(&v312);
											if v316 {
												v324 = lt64(splat64(v313 as u64), v96);
												v325 = and_r(v312, v324);
												v326 = any(&v325);
												if v326 {
													v329 = i954aa980acc44301(cx, fp.wrapping_add(4608), v325, v37);
													v330 = v329;
													v331 = i954aa980acc44301(cx, fp.wrapping_add(4608), v325, v37);
													v332 = ge64s(v330, splat64((0i64 as i64) as u64));
													v337 = ceq_r(and_r(v332, lt64(v330, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
													v338 = and_r(v325, v337);
													v339 = bsl_r(v338, splat(if false { u32::MAX } else { 0 }), v314);
													v340 = orr_r(v315, v338);
													v341 = bic_r(v325, v340);
													v342 = any(&v341);
													if v342 {
														v345 = v313.wrapping_add(1u64);
														(v312, v313, v314, v315) = (v341, v345, v339, v340);
														continue 'l62;
													} else {
														(v318, v319) = (v340, v339);
														break 'b81;
													}
												} else {
													(v318, v319) = (v315, v314);
													break 'b81;
												}
											} else {
												(v318, v319) = (v315, v314);
												break 'b81;
											}
										}
										v320 = bic_r(v299, v318);
										v321 = any(&v320);
										if v321 {
											v348 = lt64(splat64(1024u64 as u64), v96);
											v349 = v348;
											v350 = bic_r(v320, v349);
											v351 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v354 = orr_r(v348, ceq_r(v351, R([vdupq_n_u32(0); 1])));
											v355 = and_r(v320, v354);
											v356 = bsl_r(v355, splat(if false { u32::MAX } else { 0 }), v319);
											v357 = orr_r(v318, v355);
											v358 = bic_r(v320, v357);
											v359 = any(&v358);
											if v359 {
												i6067a7b45c07a0ce(cx, fp.wrapping_add(4608), v358, a0);
												(v365, v366) = (v358, 0u64);
												'l100: loop {
													v367 = any(&v365);
													if v367 {
														v370 = lt64(splat64(v366 as u64), v96);
														v371 = and_r(v365, v370);
														v372 = any(&v371);
														if v372 {
															v375 = i954aa980acc44301(cx, fp.wrapping_add(4608), v371, v304);
															v376 = v375;
															v377 = i954aa980acc44301(cx, fp.wrapping_add(4608), v371, v304);
															v378 = (l64(v376)[first(&v371) & 15] as i64);
															v379 = (l64(v377)[first(&v371) & 15] as u64);
															i1ad5a1a5ac41204b(cx, fp.wrapping_add(4608), v371, a0, v378, v379);
															v381 = bic_r(v371, v357);
															v382 = any(&v381);
															if v382 {
																v385 = v366.wrapping_add(1u64);
																(v365, v366) = (v381, v385);
																continue 'l100;
															} else {
																(v308, v309) = (v356, v357);
																break 'b63;
															}
														} else {
															(v308, v309) = (v356, v357);
															break 'b63;
														}
													} else {
														(v308, v309) = (v356, v357);
														break 'b63;
													}
												}
											} else {
												(v308, v309) = (v356, v357);
												break 'b63;
											}
										} else {
											(v308, v309) = (v319, v318);
											break 'b63;
										}
									}
								} else {
									(v308, v309) = (v197, v198);
									break 'b63;
								}
							}
							v310 = any(&v300);
							if v310 {
								'b91: {
									v389 = ceq_r(v55, splat(3u32 as u32));
									v390 = and_r(v300, v389);
									v391 = bic_r(v300, v389);
									v392 = any(&v390);
									if v392 {
										'b98: {
											if ((!a4)) {
												if v392 {
													v405 = 0u32;
													'l101: loop {
														v406 = a0.wrapping_add(51536u64);
														(((v406.wrapping_add((((v405 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v392 {
															v414 = v405.wrapping_add(1u32);
															if v392 {
																if ((v414 < 8192u32)) {
																	v405 = v414;
																	continue 'l101;
																} else {
																	(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
																	break 'b98;
																}
															} else {
																(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
																break 'b98;
															}
														} else {
															(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
															break 'b98;
														}
													}
												} else {
													(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
													break 'b98;
												}
											} else {
												(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
												break 'b98;
											}
										}
										'l98: loop {
											'b112: {
												v427 = any(&v422);
												if v427 {
													v435 = lt64(splat64(v423 as u64), v96);
													v436 = and_r(v422, v435);
													v437 = any(&v436);
													if v437 {
														'b125: {
															v440 = i954aa980acc44301(cx, fp.wrapping_add(4608), v436, v37);
															v441 = (v423 > 0u64);
															if v441 {
																v445 = bsl_r(v436, eq64(v440, splat64(0u64 as u64)), splat(if v441 { u32::MAX } else { 0 }));
																v448 = v445;
																break 'b125;
															} else {
																v448 = splat(if v441 { u32::MAX } else { 0 });
																break 'b125;
															}
														}
														'b128: {
															v452 = orr_r(v448, ge64(v440, sub64(splat64(8192u64 as u64), v424)));
															v453 = and_r(v436, v452);
															v454 = bsl_r(v453, splat(if false { u32::MAX } else { 0 }), v425);
															v455 = orr_r(v426, v453);
															v456 = bic_r(v436, v455);
															v457 = any(&v456);
															if v457 {
																v460 = bsl_w(v456, add64(v424, v440), v424);
																v461 = a0.wrapping_add(51536u64);
																v464 = add64(splat64(v461 as u64), mul64(v460, splat64(4u64 as u64)));
																v465 = i954aa980acc44301(cx, fp.wrapping_add(4608), v456, v37);
																sta_u32(v464, v456, (lo::<1, 2>(v465)));
																v470 = v460;
																break 'b128;
															} else {
																v470 = v424;
																break 'b128;
															}
														}
														if v457 {
															v472 = v423.wrapping_add(1u64);
															(v422, v423, v424, v425, v426) = (v456, v472, v470, v454, v455);
															continue 'l98;
														} else {
															(v429, v430) = (v455, v454);
															break 'b112;
														}
													} else {
														(v429, v430) = (v426, v425);
														break 'b112;
													}
												} else {
													(v429, v430) = (v426, v425);
													break 'b112;
												}
											}
											v431 = bic_r(v390, v429);
											v432 = any(&v431);
											if v432 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v398, v399) = (v430, v429);
												break 'b91;
											} else {
												(v398, v399) = (v430, v429);
												break 'b91;
											}
										}
									} else {
										(v398, v399) = (v308, v309);
										break 'b91;
									}
								}
								v400 = bsl_r(v391, splat(if false { u32::MAX } else { 0 }), v398);
								v401 = orr_r(v399, v391);
								(v180, v181) = (v401, v400);
								break 'b38;
							} else {
								(v180, v181) = (v309, v308);
								break 'b38;
							}
						} else {
							(v180, v181) = (v198, v197);
							break 'b38;
						}
					} else {
						(v180, v181) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v182 = bic_r(v102, v180);
				v183 = any(&v182);
				if v183 {
					v481 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v482 = v481;
					v483 = and_r(v182, v482);
					v484 = ld_u32(((fp as u64).wrapping_add(1288)) as *const u8, iota(0), 24);
					v487 = bsl_r(v182, and_r(v481, ceq_r(v484, splat(a3 as u32))), v181);
					v61 = v487;
					break 'b5;
				} else {
					v61 = v181;
					break 'b5;
				}
			} else {
				v61 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v61 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v61;
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacf66349c86a3f3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v34: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v57: R<1>;
	let mut v62: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v66: R<1>;
	v0 = k;
	v10 = mul_r(a4, splat(16u32 as u32));
	v12 = mul_r(({ let w0 = words1(a5); let w1 = words1(v10); let mut _o = [0u32; 16]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), v10);
	v14 = mul_r(({ let w0 = words1(a5); let w1 = words1(a4); let mut _o = [0u32; 16]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), a4);
	v19 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v21 = add_r(v12, sub_r(a5, v14));
	v24 = clt_r(sub_r(a3, v12), v10);
	v25 = bic_r(v0, v24);
	v27 = bsl_r(v25, add_r(v12, v10), a3);
	(v29, v30, v31) = (v0, v12, v21);
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v37 = clt_r(v30, v27);
				v38 = and_r(v29, v37);
				v39 = any(&v38);
				if v39 {
					'b10: {
						v43 = ceq_r(v30, v14);
						v44 = and_r(v38, v43);
						v45 = bic_r(v38, v44);
						v46 = any(&v45);
						if v46 {
							v51 = clt_r(sub_r(v27, v30), a4);
							v52 = bic_r(v45, v51);
							v54 = bsl_r(v52, add_r(v30, a4), v27);
							(v59, v60, v61) = (v45, v30, v54);
							'l9: loop {
								'b17: {
									v62 = any(&v59);
									if v62 {
										v69 = clt_r(v60, v61);
										v70 = and_r(v59, v69);
										v71 = any(&v70);
										if v71 {
											v76 = add_r(v60, R([{ let r = 0usize; vshlq_u32(sub_r(v61, v60).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v70);
											v82 = i606559b4f89b7ab8(cx, fp.wrapping_add(5120), v70, a0, v81, v19);
											v83 = v82;
											v84 = and_r(v70, v83);
											v85 = bic_r(v70, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v60);
											v88 = bsl_r(v85, v76, v61);
											(v59, v60, v61) = (v70, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v66 = bsl_r(v45, add_r(v31, sub_r(v60, v30)), v31);
								v57 = v66;
								break 'b10;
							}
						} else {
							v57 = v31;
							break 'b10;
						}
					}
					if v39 {
						v91 = add_r(v30, a4);
						(v29, v30, v31) = (v38, v91, v57);
						continue 'l1;
					} else {
						v34 = v57;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		return v34;
	}
}

