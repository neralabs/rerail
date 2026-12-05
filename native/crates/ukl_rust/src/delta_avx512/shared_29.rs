//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ord_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ac07c923fbcbbc3(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v76: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v80: R<1>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a4.wrapping_mul(16u32);
			v20 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v18 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v18 as u32));
			v22 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
			v24 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
			v27 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
			v29 = add_r(v20, sub_r(a5, v22));
			v32 = clt_r(sub_r(splat(a3 as u32), v20), splat(v18 as u32));
			v33 = bic_r(v0, v32);
			v35 = bsl_r(v33, add_r(v20, splat(v18 as u32)), splat(a3 as u32));
			(v41, v42, v43, v44) = (v0, v20, splat(v8 as u32), v29);
			'l3: loop {
				v45 = any(&v41);
				if v45 {
					v48 = clt_r(v42, v35);
					v49 = and_r(v41, v48);
					v50 = any(&v49);
					if v50 {
						'b12: {
							v54 = ceq_r(v42, v22);
							v55 = and_r(v49, v54);
							v56 = bic_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v62 = clt_r(sub_r(v35, v42), splat(a4 as u32));
								v63 = and_r(v56, v62);
								v64 = bic_r(v56, v62);
								v65 = bsl_r(v63, v35, v43);
								v67 = bsl_r(v64, add_r(v42, splat(a4 as u32)), v65);
								(v73, v74, v75) = (v56, v42, v67);
								'l11: loop {
									'b19: {
										v76 = any(&v73);
										if v76 {
											v83 = clt_r(v74, v75);
											v84 = and_r(v73, v83);
											v85 = any(&v84);
											if v85 {
												v89 = R(core::array::from_fn(|r| vshlq_u32(add_r(v74, v75).0[r], vdupq_n_s32(-1))));
												v91 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v89));
												v94 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v84, v91), 1);
												v95 = i6b31887a1f735193(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v84, a0, v94, v27);
												v96 = v95;
												v97 = and_r(v84, v96);
												v98 = bic_r(v84, v96);
												v100 = bsl_r(v97, add_r(v89, splat(1u32 as u32)), v74);
												v101 = bsl_r(v98, v89, v75);
												(v73, v74, v75) = (v84, v100, v101);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v80 = bsl_r(v56, add_r(v44, sub_r(v74, v42)), v44);
									(v70, v71) = (v67, v80);
									break 'b12;
								}
							} else {
								(v70, v71) = (v43, v44);
								break 'b12;
							}
						}
						if v50 {
							v105 = bsl_r(v49, add_r(v42, splat(a4 as u32)), v42);
							(v41, v42, v43, v44) = (v49, v105, v70, v71);
							continue 'l3;
						} else {
							v39 = v71;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v37 = i0b3e5fa5e39af0ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ad2cc67eec72800(cx: Cx) {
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
	ia02327f04d79359b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7afa46947958e02f(cx: Cx) {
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
	i606c98e1cd07a330(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b72ad2c250b8edc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v14: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla((cx.fp as u64).wrapping_add(7424), 80);
						v24 = fla((cx.fp as u64).wrapping_add(9984), 80);
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, a0, v9);
						v26 = fla((cx.fp as u64).wrapping_add(22016), 80);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v19, 80);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v19, 80);
						v29 = iaf3cd77ce41f49f2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = ib558ca5c11817299(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd63e72786303f6(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v42: R<2>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(132u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(120u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7be085742c49610a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v22.wrapping_add(((v28 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v36.wrapping_add(((v42 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v56 as u64), |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i253c10dbddb747fa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, splat64(v48 as u64), add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `ch_item_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c1f0b1b1f699471(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v57: u32;
	let mut v62: bool;
	let mut v63: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: bool;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39, v40) = (v3, v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v44 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v44 == a3)) {
							v57 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((((v57 & 255u32)) == 255u32)) {
								v62 = if any(&v36) { true } else { v38 };
								v63 = orr_r(v39, v36);
								(v76, v77, v78) = (v63, v37, v62);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v69 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v74 = if any(&v36) { v37.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69)))) } else { v37 };
					(v76, v77, v78) = (v39, v74, v38);
					break 'b10;
				}
				v79 = bic_r(v36, v76);
				v80 = any(&v79);
				if v80 {
					v83 = if any(&v79) { v40.wrapping_add(1u32) } else { v40 };
					if v80 {
						if ((v83 < v33)) {
							(v36, v37, v38, v39, v40) = (v79, v77, v78, v76, v83);
							continue 'l3;
						} else {
							(v47, v48) = (v76, v78);
							break 'b4;
						}
					} else {
						(v47, v48) = (v76, v78);
						break 'b4;
					}
				} else {
					(v47, v48) = (v76, v78);
					break 'b4;
				}
			}
		} else {
			(v47, v48) = (v14, v18);
			break 'b4;
		}
	}
	v49 = bic_r(v3, v47);
	return (if any(&v49) { false } else { v48 });
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c92ec3b3189555e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64).wrapping_add(5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64).wrapping_add(5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64).wrapping_add(5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64).wrapping_add(5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64).wrapping_add(5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64).wrapping_add(5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64).wrapping_add(5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64).wrapping_add(5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64).wrapping_add(5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64).wrapping_add(5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64).wrapping_add(5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64).wrapping_add(5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64).wrapping_add(5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64).wrapping_add(5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64).wrapping_add(5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64).wrapping_add(5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64).wrapping_add(5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64).wrapping_add(5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64).wrapping_add(5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64).wrapping_add(5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64).wrapping_add(5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64).wrapping_add(10752);
	core::ptr::copy((v22 as u64) as *const u8, (v64 as u64) as *mut u8, 168);
	return ;
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca2c84c19759070(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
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
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
	v12 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 64);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 64);
	v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v2);
	v34 = cne_r(v32, splat(0u32 as u32));
	v35 = bic_r(v2, v34);
	return bsl_r(v35, splat(1u32 as u32), splat(0u32 as u32));
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caa12d1a3f24fa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cbb4be297811059(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, a1, splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v25 = fla((cx.fp as u64).wrapping_add(8960), 80);
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v20, 80);
					v30 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v31 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v33 = cge_r(splat(a2 as u32), v31);
					v34 = and_r(v20, v33);
					v35 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v38 = clt_r(splat(a2 as u32), v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d51b1de771b419d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e1bd0d9f88218e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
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
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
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
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i87cf4d70008da87c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i268e7f65c3cb2213(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i953bc6fa19f3e17a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5c02c1a6ea1c50(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i7ac07c923fbcbbc3(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words1(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e74a9299a3550b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v64: u32;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v88: R<1>;
	let mut v92: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = (cx.fp as u64).wrapping_add(2304);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			'l3: loop {
				'b9: {
					if v31 {
						v53 = (((v33 as u64)) as *const u32).read_unaligned();
						if ((v53 < v25)) {
							v57 = (((v33 as u64)) as *const u32).read_unaligned();
							v58 = add_r(v26, splat(v57 as u32));
							{ let i = words1(v58); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								continue 'l3;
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
				'b14: {
					v40 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v40); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v44 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v44); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v50 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v51 = (a5 == 4294967295u32);
					if v51 {
						v71 = 0u32;
						break 'b14;
					} else {
						v71 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v71 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v74 = add_r(v26, splat(32u32 as u32));
					v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 1])));
					if v51 {
						v80 = 0u32;
						break 'b17;
					} else {
						v80 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v74); stj_u32(v30, splat(v80 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v82 = add_r(v26, splat(40u32 as u32));
				v83 = add_r(v26, splat(256u32 as u32));
				v84 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v82, v83, a3, a4, v84);
				core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
				(((v33 as u64)) as *mut u32).write_unaligned(4u32);
				v88 = add_r(v26, splat(72u32 as u32));
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v92 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v92;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ecce13530e7faa0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = if17330063f56c782(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ef9fda7acecff87(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v102: R<2>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v417: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v369: bool;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: u64;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v406: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v19 = 0i64;
	v32 = false;
	v33 = 0u64;
	v34 = add64(a4, splat64(324u64 as u64));
	v35 = lda_u32(v34, v5);
	v42 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v35, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
	v44 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
	v49 = lda_u32(add64(a1, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v42)), R([vdupq_n_u32(0); 1]))), v5);
	v53 = lda_u32(add64(a1, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
	v54 = fla((cx.fp as u64).wrapping_add(8704), 256);
	v55 = fla((cx.fp as u64).wrapping_add(35840), 256);
	cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 256), l64(a0), &v5, 176);
	v57 = fla((cx.fp as u64).wrapping_add(36016), 256);
	{ let i = words1(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64).wrapping_add(36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v59 = fla((cx.fp as u64).wrapping_add(36024), 256);
	{ let i = words1(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64).wrapping_add(36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(36032), 256);
	{ let i = words1(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64).wrapping_add(36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v63 = fla((cx.fp as u64).wrapping_add(36040), 256);
	{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64).wrapping_add(36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
	v67 = fla((cx.fp as u64).wrapping_add(44032), 256);
	cpyb((cx.fp as u64).wrapping_add(44032), (cx.fp as u64).wrapping_add(35840), &v5, 256);
	v69 = fla((cx.fp as u64).wrapping_add(16896), 256);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(44032), &v5, 256);
	cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(16896), &v5, 256);
	(v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v100 = any(&v73);
			if v100 {
				v106 = clt_r(v74, v53);
				v107 = and_r(v73, v106);
				v108 = any(&v107);
				if v108 {
					'b11: {
						v111 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v107, a1, v42, v74);
						v113 = add64(a1, cat_w(v111, R([vdupq_n_u32(0); 1])));
						v114 = lda_u32(v113, v107);
						v115 = bsl_r(v107, v114, v75);
						v116 = ceq_r(v115, splat(6u32 as u32));
						v119 = bsl_r(v107, orr_r(v116, ceq_r(v115, splat(8u32 as u32))), v76);
						v120 = v119;
						v121 = and_r(v107, v120);
						v122 = orr_r(v77, v121);
						v123 = bic_r(v107, v122);
						v124 = any(&v123);
						if v124 {
							'b12: {
								v129 = add64(a1, cat_w(add_r(v111, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v130 = lda_u32(v129, v123);
								v131 = bsl_r(v123, v130, v78);
								v132 = ceq_r(v131, splat(4294967295u32 as u32));
								v133 = v132;
								v134 = bic_r(v123, v133);
								v135 = any(&v134);
								if v135 {
									v164 = lda_u32(add64(a1, cat_w(add_r(v111, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v134);
									v166 = bsl_r(v134, and_r(v164, splat(255u32 as u32)), v79);
									v168 = bsl_r(v134, cne_r(v166, splat(255u32 as u32)), v132);
									(v171, v172) = (v168, v166);
									break 'b12;
								} else {
									(v171, v172) = (v132, v79);
									break 'b12;
								}
							}
							'b17: {
								v173 = v171;
								v174 = bic_r(v123, v173);
								v175 = any(&v174);
								if v175 {
									v177 = lda_u32(v113, v174);
									v178 = bsl_r(v174, v177, v80);
									v180 = bsl_r(v174, ceq_r(v178, splat(7u32 as u32)), v171);
									(v183, v184) = (v180, v178);
									break 'b17;
								} else {
									(v183, v184) = (v171, v80);
									break 'b17;
								}
							}
							v185 = v183;
							v186 = and_r(v123, v185);
							v187 = bic_r(v123, v186);
							v188 = any(&v187);
							if v188 {
								'b22: {
									v193 = lda_u32(add64(a1, cat_w(add_r(v111, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v187);
									v194 = bsl_r(v187, v193, v81);
									v195 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v187, a2, v194);
									v196 = ceq_r(v195, splat(4294967295u32 as u32));
									v197 = v196;
									v198 = bic_r(v187, v197);
									v199 = any(&v198);
									if v199 {
										v208 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v195), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v198);
										v209 = bsl_r(v198, v208, v82);
										v211 = bsl_r(v198, ceq_r(v209, splat(4294967295u32 as u32)), v196);
										(v214, v215) = (v211, v209);
										break 'b22;
									} else {
										(v214, v215) = (v196, v82);
										break 'b22;
									}
								}
								'b25: {
									v216 = v214;
									v217 = bic_r(v187, v216);
									v218 = any(&v217);
									if v218 {
										v226 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v195), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v217);
										v227 = bsl_r(v217, v226, v83);
										v229 = lda_u32(add64(a2, splat64(324u64 as u64)), v217);
										v235 = lda_u32(add64(a2, cat_w(add_r(add_r(v229, mul_r(splat(128u32 as u32), v227)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v217);
										v237 = bsl_r(v217, cne_r(v235, splat(0u32 as u32)), v84);
										v239 = bsl_r(v217, ceq_r(v237, R([vdupq_n_u32(0); 1])), v214);
										(v242, v243, v244) = (v239, v227, v237);
										break 'b25;
									} else {
										(v242, v243, v244) = (v214, v83, v84);
										break 'b25;
									}
								}
								v245 = v242;
								v246 = and_r(v187, v245);
								v247 = orr_r(v186, v246);
								v248 = bic_r(v187, v122);
								v249 = bic_r(v248, v247);
								v250 = any(&v249);
								if v250 {
									'b30: {
										v252 = lda_u32(v129, v249);
										v253 = bsl_r(v249, v252, v85);
										v254 = add_r(splat(4u32 as u32), v253);
										v255 = lda_u32(v34, v249);
										v256 = bsl_r(v249, v255, v86);
										v261 = bsl_r(v249, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v256, a5), v254))), v87);
										v264 = lda_u32(add64(a4, cat_w(v261, R([vdupq_n_u32(0); 1]))), v249);
										v267 = add64(a1, cat_w(add_r(v111, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
										v268 = lda_u32(v267, v249);
										v271 = bsl_r(v249, and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v88);
										v273 = ceq_r(v271, splat(2u32 as u32));
										v274 = and_r(v249, v273);
										v275 = bic_r(v249, v273);
										v276 = any(&v274);
										if v276 {
											v279 = i159bdcc782ae4616(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v274, a2, a3, v195);
											v280 = bsl_r(v274, v279, v89);
											v283 = v280;
											break 'b30;
										} else {
											v283 = v89;
											break 'b30;
										}
									}
									'b33: {
										v284 = bsl_r(v275, splat(4294967295u32 as u32), v283);
										v285 = ceq_r(v284, splat(4294967295u32 as u32));
										v288 = and_r(v285, cne_r(and_r(v264, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v289 = v288;
										v290 = and_r(v249, v289);
										v291 = any(&v290);
										if v291 {
											v293 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v290, a2, a3, v195);
											v295 = bsl_r(v290, cne_r(v293, splat(4294967295u32 as u32)), v288);
											v298 = v295;
											break 'b33;
										} else {
											v298 = v288;
											break 'b33;
										}
									}
									'b36: {
										v299 = v298;
										v300 = and_r(v249, v299);
										v301 = bic_r(v249, v299);
										v302 = any(&v300);
										if v302 {
											v304 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v300, a2, a3, v195);
											v305 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v300, a2, a3, v195);
											v306 = lda_u64(a3, v300);
											v308 = lda_u32(add64(a3, splat64(24u64 as u64)), v300);
											v313 = lda_u32(add64(v306, mul64(cat_w(add_r(v308, v305), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v300);
											v314 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v300, a0, v313);
											v315 = bsl_w(v300, v314, v90);
											v317 = lda_u32(add64(v315, splat64(344u64 as u64)), v300);
											v318 = bsl_r(v300, v317, v91);
											v320 = i52e7553c6e82137c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v300, a0, a3, v304, v264, sub_r(v318, splat(1u32 as u32)));
											v321 = bsl_w(v300, v320, v92);
											(v324, v325, v326) = (v321, v315, v318);
											break 'b36;
										} else {
											(v324, v325, v326) = (v92, v90, v91);
											break 'b36;
										}
									}
									'b41: {
										v327 = any(&v301);
										if v327 {
											'b42: {
												v330 = cne_r(v284, splat(4294967295u32 as u32));
												v331 = and_r(v301, v330);
												v332 = bic_r(v301, v330);
												v333 = any(&v331);
												if v333 {
													v348 = lda_u64(a3, v331);
													v350 = lda_u32(add64(a3, splat64(24u64 as u64)), v331);
													v355 = lda_u32(add64(v348, mul64(cat_w(add_r(v350, v284), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v331);
													v356 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v331, a0, v355);
													v357 = bsl_w(v331, v356, v93);
													v359 = lda_u32(add64(v357, splat64(344u64 as u64)), v331);
													v360 = bsl_r(v331, v359, v94);
													v362 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v331, v357, v264, sub_r(v360, splat(1u32 as u32)));
													v363 = bsl_w(v331, v362, v324);
													(v366, v367, v368) = (v363, v357, v360);
													break 'b42;
												} else {
													(v366, v367, v368) = (v324, v93, v94);
													break 'b42;
												}
											}
											v369 = any(&v332);
											if v369 {
												'b47: {
													v371 = lda_u32(v267, v332);
													v374 = bsl_r(v332, and_r(R(core::array::from_fn(|r| vshlq_u32(v371.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v95);
													v375 = lda_u32(v34, v332);
													v376 = bsl_r(v332, v375, v96);
													v381 = bsl_r(v332, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v376, a5), splat(2u32 as u32)))), v97);
													v384 = lda_u32(add64(a4, cat_w(v381, R([vdupq_n_u32(0); 1]))), v332);
													v386 = id292c335a51e7b53(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, v54, v195, v374, v384);
													v393 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v195), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v332);
													v394 = bsl_r(v332, v393, v98);
													v395 = sub_r(v394, splat(1u32 as u32));
													v396 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, a0, v386, v264);
													v397 = fla((cx.fp as u64).wrapping_add(34048), 80);
													v398 = (l64(a0)[first(&v332) & 15] as u64);
													v400 = eq64(a0, splat64(v398 as u64));
													v401 = bic_r(v332, v400);
													v402 = any(&v401);
													if v402 {
														i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, a0, v396);
														v406 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(46080), &v332, 80);
														break 'b47;
													} else {
														idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, v398, v396);
														v410 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(46080), &v332, 80);
														break 'b47;
													}
												}
												v413 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, v397, v264, v395);
												v414 = bsl_w(v332, v413, v366);
												(v336, v337, v338, v339, v340, v341, v342) = (v414, v367, v368, v374, v376, v381, v394);
												break 'b41;
											} else {
												(v336, v337, v338, v339, v340, v341, v342) = (v366, v367, v368, v95, v96, v97, v98);
												break 'b41;
											}
										} else {
											(v336, v337, v338, v339, v340, v341, v342) = (v324, v93, v94, v95, v96, v97, v98);
											break 'b41;
										}
									}
									v344 = lt64s(v99, v336);
									v345 = and_r(v249, v344);
									v346 = bsl_w(v345, v336, v99);
									(v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159) = (v131, v172, v184, v194, v215, v243, v244, v253, v256, v261, v271, v284, v325, v326, v336, v337, v338, v339, v340, v341, v342, v346);
									break 'b11;
								} else {
									(v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159) = (v131, v172, v184, v194, v215, v243, v244, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99);
									break 'b11;
								}
							} else {
								(v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159) = (v131, v172, v184, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99);
								break 'b11;
							}
						} else {
							(v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159) = (v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99);
							break 'b11;
						}
					}
					if v124 {
						v417 = bsl_r(v123, add_r(v74, splat(1u32 as u32)), v74);
						(v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99) = (v123, v417, v115, v119, v122, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159);
						continue 'l1;
					} else {
						v102 = v159;
						break 'b6;
					}
				} else {
					v102 = v99;
					break 'b6;
				}
			} else {
				v102 = v99;
				break 'b6;
			}
		}
		return add64(v102, splat64((1i64 as i64) as u64));
	}
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4bb1f8f6fa3813(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1) & 15] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ifeb2945ae28a2716(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v28 = lo::<1, 2>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<1, 2>(v26);
			v30 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<1, 2>(v30);
			(v37, v38, v39) = (v1, splat(1u32 as u32), v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(v38, v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i9a07ca851debc37f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, v28, v38, 1u32, 2u32, add_r(sub_r(a3, v29), v38));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v56 = bsl_r(v44, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v44, v56, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = icfa6456dcdf4ea9c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4c9ae55a832550(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b3: {
		v2 = k;
		v16 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<1, 2>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<1, 2>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<1, 2>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ia36476c8eea71acc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7cab56413352e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8027d9eca0c3a10b(cx: Cx) {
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
	i1b1052ba0d6e5e22(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802d65a46430d49e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v7 = ceq_r(a1, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(5888), 80);
			idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v8, a0, a1);
			v13 = fla((cx.fp as u64).wrapping_add(17920), 80);
			cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v8, 80);
			v16 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v17 = bsl_r(v8, v16, splat(0u32 as u32));
			v20 = v17;
			break 'b3;
		} else {
			v20 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80373a1c90a0cf3e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i8368182775b64609(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			if4836547989d1d1f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			ia22cd66357b34af7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, splat64(v125 as u64), v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80725549505c2618(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = if04cad934be4a327(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla((cx.fp as u64).wrapping_add(3584), 8);
						cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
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
					v53 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla((cx.fp as u64).wrapping_add(3584), 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80a27087cccd78aa(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(32u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = ib93ffd725ad279b7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80b31cf70422dad2(cx: Cx) {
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
	idf5640306fc0d771(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81576643fc9dbf9c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: bool;
	let mut v44: u32;
	v1 = k;
	v12 = (l64(a1)[first(&v1) & 15] as u64);
	v14 = eq64(a1, splat64(v12 as u64));
	v15 = bic_r(v1, v14);
	v16 = any(&v15);
	if v16 {
		if ((a6 < a7)) {
			v22 = a6;
			'l5: loop {
				'b8: {
					v24 = i44752ee6968a7169(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v22, 1u32);
					v26 = (((v24 as i64)) as u32);
					v27 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), splat(v26 as u32));
					v28 = fla((cx.fp as u64).wrapping_add(14592), 80);
					if v16 {
						i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v27);
						v33 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
						break 'b8;
					} else {
						idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v12, v27);
						v37 = fla((cx.fp as u64).wrapping_add(26624), 80);
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
						break 'b8;
					}
				}
				v40 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v28, splat(v26 as u32), splat(a5 as u32));
				i58a5666993515ebb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v40, 1u64);
				v42 = any(&v1);
				if v42 {
					v44 = v22.wrapping_add(1u32);
					if v42 {
						if ((v44 < a7)) {
							v22 = v44;
							continue 'l5;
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
		ia45196c741cc5d66(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81945b3ffeb5400f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8198d795e8f05efe(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v27);
				v42 = ib2c704c6b4cfd747(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = ibfd33d265290e1c5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8199f3e0a41363ac(cx: Cx) {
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
	ie4cb74fa0c16db6f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81e77305382ce93b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v13 = fla((cx.fp as u64).wrapping_add(58880), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(58880), &v2, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
		v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(42496), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(42496), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39424), 64);
		cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v2);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = fla((cx.fp as u64).wrapping_add(39424), 208);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(7424), &v36, 208);
			v41 = fla((cx.fp as u64).wrapping_add(39608), 208);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39608)) as *const u8, iota(0), 208);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v36);
			v45 = add_r(v44, splat(8u32 as u32));
			v46 = fla((cx.fp as u64).wrapping_add(25088), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v10);
			v48 = fla((cx.fp as u64).wrapping_add(54784), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(54784), &v36, 216);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v51 = fla((cx.fp as u64).wrapping_add(32000), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(54784), &v36, 216);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v56 = add_r(v50, v55);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v36, 64);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v60 = lda_u32(add64(v58, splat64(4u64 as u64)), v36);
			v61 = mul_r(v56, v60);
			v63 = cgt_r(v45, v61);
			v64 = bic_r(v36, v63);
			v66 = bsl_r(v36, bsl_r(v64, v61, v45), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81eb5ed09b5ceb99(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = i97aeaddc116d122b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = ib558ca5c11817299(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 1])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81fa0d5fee57d7af(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i31248ce50643e5df(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = ib79ddb586f192cc2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

