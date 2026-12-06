//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe fn i2d6edd3511e88b5c(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(j as u64 * 4)) as *mut u8);
		v17 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(j as u64 * 4)) as *mut u8);
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
		stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(j as u64 * 4)) as *mut u8);
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ldg_u32_o(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `consolidate_stats`'s chunk of every lane.
pub(super) unsafe fn i2d7782c716ee6133(cx: Cx) {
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
	i1f9821e6823913ae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `own_print`, called.
pub(super) unsafe fn i2d89fee557973d2b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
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
					v31 = ia400214a300668e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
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
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `seq_line`, called.
pub(super) unsafe fn i2df595e30a919529(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) {
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<2>;
	let mut v77: R<4>;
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
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v77 = fla((cx.fp as u64).wrapping_add(5120), 32);
	stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v63 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `probe_of_key`, called.
pub(super) unsafe fn i2e2596b7a1c42806(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(6912), 352);
	icd28e2247e0839e6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v21, a4);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
	v26 = fla((cx.fp as u64).wrapping_add(18432), 352);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `wave_head_claim_items`'s chunk of every lane.
pub(super) unsafe fn i2e576e867e8ec3d7(cx: Cx) {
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
	ic01c52c995b8bcae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_run_walk`, called.
pub(super) unsafe fn i2e8e1c8aa80e4863(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: bool, a5: u64, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v36: i32;
	let mut v37: bool;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v70: R<2>;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: bool;
	let mut v81: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v149: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v151: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v136: u32;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v214: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v237: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v227: u32;
	let mut v251: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v269: u64;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	'b3: {
		v4 = k;
		v14 = 0u32;
		v36 = 0i32;
		v37 = false;
		v39 = (((a0.wrapping_add(208u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v45 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v39.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 0u32)) {
			v70 = a7;
			break 'b3;
		} else {
			v51 = a0.wrapping_add(200u64);
			v52 = (cx.fp as u64).wrapping_add(18944);
			core::ptr::copy((v51 as u64) as *const u8, (v52 as u64) as *mut u8, 48);
			v54 = (((v52 as u64)) as *const u64).read_unaligned();
			v55 = (cx.fp as u64).wrapping_add(18968);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v57 = add_r(splat(v56 as u32), a3);
			v61 = ldg_u32_o((0u64.wrapping_add((v54 as u64))) as *const u8, ix_on(v4, v57), 4);
			v62 = iffd78ce768041283(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v61);
			v63 = i475298e41aafff84(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v43, a2);
			v65 = 328u32.wrapping_add(4u32.wrapping_mul(v47));
			v68 = (((v41.wrapping_add(((v65 as u64))) as u64)) as *const u32).read_unaligned();
			(v72, v73, v74, v75, v76, v77, v78) = (v4, 0u32, splat(4294967295u32 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
			'l4: loop {
				'b9: {
					v79 = any(&v72);
					if v79 {
						'b10: {
							v88 = (v73 < v68);
							if v88 {
								v92 = bsl_r(v72, ceq_r(v74, splat(4294967295u32 as u32)), splat(if v88 { u32::MAX } else { 0 }));
								v95 = v92;
								break 'b10;
							} else {
								v95 = splat(if v88 { u32::MAX } else { 0 });
								break 'b10;
							}
						}
						v96 = v95;
						v97 = and_r(v72, v96);
						v98 = any(&v97);
						if v98 {
							'b20: {
								v100 = bsl_r(v97, splat(v65 as u32), v75);
								v101 = add_r(v100, splat(4u32 as u32));
								v102 = 5u32.wrapping_mul(v73);
								v104 = 4u32.wrapping_mul(v102.wrapping_add(0u32));
								v105 = add_r(v101, splat(v104 as u32));
								v108 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v97, v105), 1);
								v109 = bsl_r(v97, v108, v76);
								v110 = ceq_r(v109, a3);
								v111 = v110;
								v112 = and_r(v97, v111);
								v113 = any(&v112);
								if v113 {
									v116 = bsl_r(v112, splat(v65 as u32), v77);
									v117 = add_r(v116, splat(4u32 as u32));
									v119 = 4u32.wrapping_mul(v102.wrapping_add(1u32));
									v120 = add_r(v117, splat(v119 as u32));
									v123 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v112, v120), 1);
									v124 = bsl_r(v112, v123, v78);
									v126 = bsl_r(v112, ceq_r(v124, v63), v110);
									(v129, v130, v131) = (v126, v116, v124);
									break 'b20;
								} else {
									(v129, v130, v131) = (v110, v77, v78);
									break 'b20;
								}
							}
							v132 = v129;
							v133 = and_r(v97, v132);
							v134 = bsl_r(v133, splat(v73 as u32), v74);
							if v98 {
								v136 = v73.wrapping_add(1u32);
								(v72, v73, v74, v75, v76, v77, v78) = (v97, v136, v134, v100, v109, v130, v131);
								continue 'l4;
							} else {
								v81 = v134;
								break 'b9;
							}
						} else {
							v81 = v74;
							break 'b9;
						}
					} else {
						v81 = v74;
						break 'b9;
					}
				}
				v83 = ceq_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v4, v83);
				v85 = bic_r(v4, v84);
				v86 = any(&v85);
				if v86 {
					v141 = eor_r(splat(2654435769u32 as u32), orr_r(a3, R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v144, v145, v146, v147, v148) = (v85, 0u32, splat(v14 as u32), v141, splat(v14 as u32));
					'l15: loop {
						'b23: {
							v149 = any(&v144);
							if v149 {
								v185 = add_r(a2, splat(8u32 as u32));
								v188 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v144, v185), 1);
								v189 = bsl_r(v144, v188, v146);
								v191 = clt_r(splat(v145 as u32), v189);
								v192 = and_r(v144, v191);
								v193 = any(&v192);
								if v193 {
									'b29: {
										v199 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((v145 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v200 = and_r(v192, v199);
										v201 = any(&v200);
										if v201 {
											v208 = bsl_r(v200, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v145))) as u32)), v148);
											v209 = i7e2dac21cfe20ce3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v200, a0, a1, v208);
											v210 = v209;
											v214 = bsl_r(v200, mul_r(eor_r(v147, (lo::<2, 4>(v210))), splat(2246822519u32 as u32)), v147);
											v219 = bsl_r(v200, mul_r(eor_r(v214, (lo::<2, 4>(shr64(v210, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v147);
											(v222, v223) = (v219, v208);
											break 'b29;
										} else {
											(v222, v223) = (v147, v148);
											break 'b29;
										}
									}
									v224 = bic_r(v192, v84);
									v225 = any(&v224);
									if v225 {
										v227 = v145.wrapping_add(1u32);
										(v144, v145, v146, v147, v148) = (v224, v227, v189, v222, v223);
										continue 'l15;
									} else {
										v151 = v222;
										break 'b23;
									}
								} else {
									v151 = v147;
									break 'b23;
								}
							} else {
								v151 = v147;
								break 'b23;
							}
						}
						v153 = eor_r(v151, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v155 = lda_u32(add64(v62, splat64(344u64 as u64)), v85);
						v156 = sub_r(v155, splat(1u32 as u32));
						v157 = v65.wrapping_add(4u32);
						v158 = mul_r(splat(5u32 as u32), v81);
						v161 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(4u32 as u32))));
						v164 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v161), 1);
						v167 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(3u32 as u32))));
						v170 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v167), 1);
						v173 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(2u32 as u32))));
						v176 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v173), 1);
						v180 = add_r(v170, mul_r(splat(4u32 as u32), and_r(v153, sub_r(v176, splat(1u32 as u32)))));
						v183 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v180), 1);
						(v230, v231, v232, v233, v234, v235, v236) = (v85, v183, splat(v36 as u32), v84, splat(if v37 { u32::MAX } else { 0 }), a7, a7);
						'l28: loop {
							'b36: {
								v237 = any(&v230);
								if v237 {
									v246 = cne_r(v231, splat(0u32 as u32));
									v247 = and_r(v230, v246);
									v248 = any(&v247);
									if v248 {
										'b41: {
											v251 = sub_r(v231, splat(1u32 as u32));
											v253 = lda_u64(add64(v62, splat64(600u64 as u64)), v247);
											v254 = mul_r(splat(4u32 as u32), v251);
											v259 = lda_u32(add64(v62, add64(v253, cat_w(v254, R([vdupq_n_u32(0); 2])))), v247);
											v260 = bsl_r(v247, v259, v232);
											v262 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v260.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v263 = and_r(v247, v262);
											v264 = bic_r(v247, v263);
											v265 = bic_r(v264, v233);
											v266 = any(&v265);
											if v266 {
												'b42: {
													v269 = (cx.fp as u64).wrapping_add(13312);
													core::ptr::copy((v51 as u64) as *const u8, (v269 as u64) as *mut u8, 48);
													v271 = (cx.fp as u64).wrapping_add(13356);
													v272 = (((v271 as u64)) as *const u32).read_unaligned();
													v273 = (v272 == 4u32);
													if v273 {
														v283 = (cx.fp as u64).wrapping_add(13348);
														v284 = (((v283 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v265, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v273 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b42;
													} else {
														v289 = splat(if v273 { u32::MAX } else { 0 });
														break 'b42;
													}
												}
												'b47: {
													v290 = bsl_r(v265, v289, v234);
													v291 = v290;
													v292 = and_r(v265, v291);
													v293 = any(&v292);
													if v293 {
														v295 = iad635f823241ca11(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v292, v62, v251, v156);
														v298 = bsl_r(v292, ge64s(v295, splat64(((v45 as i64)) as u64)), v290);
														v301 = v298;
														break 'b47;
													} else {
														v301 = v290;
														break 'b47;
													}
												}
												v302 = v301;
												v303 = and_r(v265, v302);
												v304 = orr_r(v263, v303);
												v305 = bic_r(v265, v304);
												v306 = bic_r(v305, v233);
												v307 = any(&v306);
												if v307 {
													v309 = i18dc043fe999a3d6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v306, splat64(a0 as u64), a1, a2, v62, v251);
													v311 = ceq_r(v309, R([vdupq_n_u32(0); 2]));
													v312 = and_r(v306, v311);
													v313 = orr_r(v304, v312);
													v314 = bic_r(v306, v313);
													v315 = bic_r(v314, v233);
													v316 = any(&v315);
													if v316 {
														v320 = ife460e1e385d3e6f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v315, a0, a1, a2, orr_r(v251, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v235);
														v321 = bsl_r(v315, v320, v235);
														if a4 {
															v324 = bsl_r(v315, v320, v236);
															v325 = orr_r(v233, v315);
															(v276, v277, v278, v279) = (v325, v290, v321, v324);
															break 'b41;
														} else {
															(v276, v277, v278, v279) = (v233, v290, v321, v236);
															break 'b41;
														}
													} else {
														(v276, v277, v278, v279) = (v233, v290, v235, v236);
														break 'b41;
													}
												} else {
													(v276, v277, v278, v279) = (v233, v290, v235, v236);
													break 'b41;
												}
											} else {
												(v276, v277, v278, v279) = (v233, v234, v235, v236);
												break 'b41;
											}
										}
										v280 = bic_r(v247, v276);
										v281 = any(&v280);
										if v281 {
											v328 = add_r(v164, v254);
											v331 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v280, v328), 1);
											(v230, v231, v232, v233, v234, v235, v236) = (v280, v331, v260, v276, v277, v278, v279);
											continue 'l28;
										} else {
											(v239, v240, v241) = (v276, v278, v279);
											break 'b36;
										}
									} else {
										(v239, v240, v241) = (v233, v235, v236);
										break 'b36;
									}
								} else {
									(v239, v240, v241) = (v233, v235, v236);
									break 'b36;
								}
							}
							v242 = bic_r(v85, v239);
							v243 = bsl_r(v242, v240, v241);
							v70 = v243;
							break 'b3;
						}
					}
				} else {
					v70 = a7;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `wv_px_first`, called.
pub(super) unsafe fn i2eb60fbad263f2ab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v16: bool;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v60: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v49: u32;
	let mut v50: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v52: u32;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v98: u32;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v87: bool;
	let mut v93: bool;
	let mut v91: bool;
	let mut v94: bool;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		if ((0u32 <= a3)) {
			(v19, v20, v21) = (0u32, v16, v12);
			'l3: loop {
				'b9: {
					v23 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v35 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v28)) as u64))) as u64)) as *const u32).read_unaligned();
					v39 = (((a0.wrapping_add(((v35.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v40 = (1u32 < v39);
					if v40 {
						v60 = (v19 < a3);
						if v60 {
							v63 = v60;
							break 'b9;
						} else {
							v66 = (1u32 < a4);
							v63 = v66;
							break 'b9;
						}
					} else {
						v63 = v40;
						break 'b9;
					}
				}
				'b13: {
					if v63 {
						(v49, v50, v51) = (1u32, v20, v21);
						'l12: loop {
							'b18: {
								v52 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v19, v49);
								if ((v52 == a5)) {
									v70 = orr_r(v51, v4);
									(v73, v74) = (v70, false);
									break 'b18;
								} else {
									(v73, v74) = (v51, v50);
									break 'b18;
								}
							}
							v75 = bic_r(v4, v73);
							v76 = any(&v75);
							if v76 {
								v78 = v49.wrapping_add(1u32);
								if v76 {
									'b31: {
										v81 = (v78 < v39);
										if v81 {
											'b32: {
												v84 = (v19 < a3);
												if v84 {
													v93 = v84;
													break 'b32;
												} else {
													v91 = if any(&v75) { ((v78 < a4)) } else { v84 };
													v93 = v91;
													break 'b32;
												}
											}
											v94 = if any(&v75) { v93 } else { v81 };
											v87 = v94;
											break 'b31;
										} else {
											v87 = v81;
											break 'b31;
										}
									}
									if v87 {
										(v49, v50, v51) = (v78, v74, v73);
										continue 'l12;
									} else {
										(v55, v56) = (v73, v74);
										break 'b13;
									}
								} else {
									(v55, v56) = (v73, v74);
									break 'b13;
								}
							} else {
								(v55, v56) = (v73, v74);
								break 'b13;
							}
						}
					} else {
						(v55, v56) = (v21, v20);
						break 'b13;
					}
				}
				v57 = bic_r(v4, v55);
				v58 = any(&v57);
				if v58 {
					v98 = v19.wrapping_add(1u32);
					if v58 {
						if ((v98 <= a3)) {
							(v19, v20, v21) = (v98, v56, v55);
							continue 'l3;
						} else {
							(v42, v43) = (v55, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v55, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v55, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v12, v16);
			break 'b4;
		}
	}
	v44 = bic_r(v4, v42);
	return (if any(&v44) { true } else { v43 });
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn i2ecb6c58c96045f5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b3: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v12 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words2(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `state_has`, called.
pub(super) unsafe fn i2f6634d0670bc753(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = fla((cx.fp as u64).wrapping_add(24832), 352);
	ia1dbc95440457e2b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = fla((cx.fp as u64).wrapping_add(66048), 352);
	cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `clif_col_at`, called.
pub(super) unsafe fn i2f714c5ed11e2309(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: u64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `clif_f16_size`, called.
pub(super) unsafe fn i2f87bb8829a640be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i7ca07c053788e3d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i2fd7b40a6ae107cf(cx: Cx) {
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
	i104c7a1b845f7dfe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_find`, called.
pub(super) unsafe fn i303b56bc6576cdd2(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	let mut v53: u32;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 2]);
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (0u32, v6, v7, v6);
					'l6: loop {
						'b10: {
							v31 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = orr_r(v23, v1);
								(v44, v45) = (v41, v21);
								break 'b10;
							} else {
								(v44, v45) = (v23, v22);
								break 'b10;
							}
						}
						v46 = bic_r(v1, v44);
						v47 = any(&v46);
						if v47 {
							v49 = v21.wrapping_add(1u32);
							if v47 {
								v52 = (((v15 as u64)) as *const u32).read_unaligned();
								v53 = if any(&v46) { v52 } else { v24 };
								if ((v49 < v53)) {
									(v21, v22, v23, v24) = (v49, v45, v44, v53);
									continue 'l6;
								} else {
									(v34, v35) = (v44, v45);
									break 'b7;
								}
							} else {
								(v34, v35) = (v44, v45);
								break 'b7;
							}
						} else {
							(v34, v35) = (v44, v45);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v7, v6);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `ukl_stc_u32`, called.
pub(super) unsafe fn i30ab9f8c9e3139e1(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<4>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32_o(v20, v15, (lo::<2, 4>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		ic3092915afdacaf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `px_insert`, called.
pub(super) unsafe fn i311416a6ce811c7c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	v0 = k;
	v7 = 0u32;
	v15 = (l64(a0)[first(&v0) & 7] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0) & 7] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32_o(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v0);
		(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v0, 0u32, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
		'l3: loop {
			v47 = any(&v34);
			if v47 {
				v50 = clt_r(splat(v35 as u32), v30);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b10: {
						v55 = bsl_r(v51, v27, v36);
						v56 = add_r(v55, splat(4u32 as u32));
						v57 = 5u32.wrapping_mul(v35);
						v63 = lda_u32(add64(a0, cat_w(add_r(v56, splat(4u32.wrapping_mul(v57.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v51);
						v64 = bsl_r(v51, v63, v37);
						v66 = cne_r(v64, a2);
						v67 = and_r(v51, v66);
						v68 = bic_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v72 = bsl_r(v68, v27, v38);
							v73 = add_r(v72, splat(4u32 as u32));
							v79 = lda_u32(add64(a0, cat_w(add_r(v73, splat(4u32.wrapping_mul(v57.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v80 = bsl_r(v68, v79, v39);
							v81 = bsl_r(v68, v27, v40);
							v82 = add_r(v81, splat(4u32 as u32));
							v88 = lda_u32(add64(a0, cat_w(add_r(v82, splat(4u32.wrapping_mul(v57.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v89 = bsl_r(v68, v88, v41);
							v90 = bsl_r(v68, v27, v42);
							v91 = add_r(v90, splat(4u32 as u32));
							v97 = lda_u32(add64(a0, cat_w(add_r(v91, splat(4u32.wrapping_mul(v57.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v98 = bsl_r(v68, v97, v43);
							v99 = iec0807fff467be97(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
							v108 = { let a = l64(v106); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v109 = bsl_r(v68, v108, v44);
							v110 = bsl_r(v68, v27, v45);
							v111 = add_r(v110, splat(4u32 as u32));
							v117 = lda_u32(add64(a0, cat_w(add_r(v111, splat(4u32.wrapping_mul(v57.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v118 = bsl_r(v68, v117, v46);
							sta_u32(add64(a0, cat_w(add_r(v118, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v68, v109);
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v72, v80, v81, v89, v90, v98, v109, v110, v118);
							break 'b10;
						} else {
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v38, v39, v40, v41, v42, v43, v44, v45, v46);
							break 'b10;
						}
					}
					if v52 {
						v136 = v35.wrapping_add(1u32);
						(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v51, v136, v55, v64, v126, v127, v128, v129, v130, v131, v132, v133, v134);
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
		ibffd84e3106d9e89(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `wave_head_scan_items`'s chunk of every lane.
pub(super) unsafe fn i3166c7b7ec324e1a(cx: Cx) {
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
	i8baf196f38beb75b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_side`, called.
pub(super) unsafe fn i3179615a9bd59c4d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v49: u32;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v101: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<4>;
	let mut v179: R<2>;
	let mut v182: u64;
	let mut v189: u64;
	let mut v187: u64;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v15 = 0u64;
		v25 = 4u32.wrapping_mul(a3);
		v31 = (((a1.wrapping_add((((44u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add((((60u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v39 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v40 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, v39, 4u32);
		v41 = lo::<2, 4>(v40);
		v43 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, add_r(v39, splat(4u32 as u32)), 4u32);
		v44 = lo::<2, 4>(v43);
		v49 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = sub_r(splat(v49.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v39);
		v54 = clt_r(splat(4u32 as u32), v52);
		v55 = bic_r(v5, v54);
		v56 = bsl_r(v55, v52, splat(4u32 as u32));
		v58 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v60 = ceq_r(v58, splat(0u32 as u32));
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v66 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v58, splat(1u32 as u32))));
			v68 = clt_r(v66, v44);
			v69 = bic_r(v61, v68);
			v71 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v61, a0, v31, bsl_r(v69, v44, v66), 2u32);
			v73 = bsl_r(v61, (lo::<2, 4>(v71)), splat(0u32 as u32));
			v76 = v73;
			break 'b3;
		} else {
			v76 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v78 = add_r(v41, mul_r(splat(2u32 as u32), v58));
	v80 = clt_r(v78, v44);
	v81 = bic_r(v5, v80);
	v83 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v81, v44, v78), 2u32);
	v84 = lo::<2, 4>(v83);
	v86 = add_r(v41, mul_r(splat(2u32 as u32), v56));
	v89 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v91, v92, v93, v94, v95, v96, v97, v98) = (v5, v76, splat(v13 as u32), splat(v13 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v13 as u32), v76);
	'l4: loop {
		'b9: {
			v99 = any(&v91);
			if v99 {
				v131 = clt_r(v92, v84);
				v132 = and_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add_r(v86, v92);
					v138 = clt_r(v136, v44);
					v139 = and_r(v132, v138);
					v140 = bic_r(v132, v138);
					v142 = bsl_r(v140, v44, bsl_r(v139, v136, v93));
					v143 = bsl_r(v132, v142, v94);
					v144 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v132, a0, v31, v143, 8u32);
					v145 = bsl_w(v132, v144, v95);
					v146 = orr_r(v145, splat64(9259542123273814144u64 as u64));
					v149 = sub64(v146, and_r(v89, splat64(((!9259542123273814144u64)) as u64)));
					v151 = and_r(mvn_r(v145), v89);
					v153 = mvn_r(eor_r(v145, v89));
					v157 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v151, and_r(v153, mvn_r(v149))));
					v158 = sub_r(v84, v92);
					v160 = cge_r(v158, splat(8u32 as u32));
					v161 = and_r(v132, v160);
					v162 = bic_r(v132, v160);
					v163 = bsl_w(v161, v157, v96);
					v169 = bsl_w(v162, and_r(v157, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v158), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v163);
					v171 = v169;
					v172 = { let w0 = l64(v171); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v174 = bsl_r(v132, (lo::<2, 4>(v172)), v97);
					v176 = bsl_r(v132, add_r(v98, v174), v98);
					if v133 {
						v179 = add_r(v92, splat(8u32 as u32));
						(v91, v92, v93, v94, v95, v96, v97, v98) = (v132, v179, v142, v143, v145, v169, v174, v176);
						continue 'l4;
					} else {
						v101 = v176;
						break 'b9;
					}
				} else {
					v101 = v98;
					break 'b9;
				}
			} else {
				v101 = v98;
				break 'b9;
			}
		}
		'b14: {
			v106 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = (v106.wrapping_shr(((v25.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v113 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v115 = clt_r(v113, v44);
			v116 = bic_r(v5, v115);
			v118 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v116, v44, v113), 2u32);
			v120 = add_r(v86, (lo::<2, 4>(v118)));
			v122 = add_r(v120, mul_r(v101, splat(v110 as u32)));
			v124 = clt_r(v122, v44);
			v125 = bic_r(v5, v124);
			v127 = if72f8b37343028be(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v125, v44, v122), 8u32);
			if ((v110 >= 8u32)) {
				v182 = (!0u64);
				v189 = v182;
				break 'b14;
			} else {
				v187 = 1u64.wrapping_shl(((v110.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v189 = v187;
				break 'b14;
			}
		}
		return and_r(v127, splat64(v189 as u64));
	}
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn i32423d47dccd7570(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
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
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: i64;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v167: R<4>;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: R<2>;
	let mut v180: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, v63);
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
					v109 = fla((cx.fp as u64).wrapping_add(26624), 4);
					stj_u32(v106, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(j as u64 * 4)) as *mut u8);
					v111 = fla((cx.fp as u64).wrapping_add(19968), 200);
					v112 = fla((cx.fp as u64).wrapping_add(26368), 4);
					v113 = i5f67426341100433(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, v57, v71, v74, v97, v111, v112);
					v115 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, v57, v115);
					v117 = (cx.fp as u64).wrapping_add(33280);
					core::ptr::copy((v57 as u64) as *const u8, (v117 as u64) as *mut u8, 176);
					v119 = (((v74 as u64)) as *const u64).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v106, v117, ((v119 as u32)));
					v123 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, v57, v123);
					v126 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v127 = (v126 as u32);
					v128 = fla((cx.fp as u64).wrapping_add(28160), 136);
					zrob((cx.fp as u64).wrapping_add(28160), &v106, 136);
					zro(at((cx.fp as u64).wrapping_add(28160), iota(0), 136), &v106, 32);
					stj_u32(v106, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28160)).wrapping_add(j as u64 * 136)) as *mut u8);
					v132 = fla((cx.fp as u64).wrapping_add(28192), 136);
					zro(at((cx.fp as u64).wrapping_add(28192), iota(0), 136), &v106, 32);
					stj_u32(v106, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28192)).wrapping_add(j as u64 * 136)) as *mut u8);
					v135 = fla((cx.fp as u64).wrapping_add(28224), 136);
					zro(at((cx.fp as u64).wrapping_add(28224), iota(0), 136), &v106, 64);
					stj_u64(v106, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(28224)).wrapping_add(j as u64 * 136)) as *mut u8);
					v138 = fla((cx.fp as u64).wrapping_add(28288), 136);
					stj_u8(v106, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(28288)).wrapping_add(j as u64 * 136)) as *mut u8);
					v140 = fla((cx.fp as u64).wrapping_add(28292), 136);
					v142 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
					stj_u32(v106, splat(((v142 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(28292)).wrapping_add(j as u64 * 136)) as *mut u8);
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
							stj_u32(v106, v163, |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(32u64).wrapping_add((v151 as u64))).wrapping_add(j as u64 * 136)) as *mut u8);
							v165 = add64(v128, splat64(64u64 as u64));
							v166 = v150.wrapping_mul(8u64);
							v167 = add64(v165, splat64(v166 as u64));
							v172 = (((v71.wrapping_add((((4u32.wrapping_add(v147) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, v57, v172);
							stj_u64(v106, splat64(v173 as u64), |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(64u64).wrapping_add((v166 as u64))).wrapping_add(j as u64 * 136)) as *mut u8);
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
				v176 = i1d4a7cbe6f3f6bdd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v106, v111, v128, v113, v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_step`, called.
pub(super) unsafe fn i32d651b54b271c86(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				'b7: {
					v31 = (v25 < a2);
					if v31 {
						v35 = bsl_r(v24, clt_r(splat(v25 as u32), v21), splat(if v31 { u32::MAX } else { 0 }));
						v38 = v35;
						break 'b7;
					} else {
						v38 = splat(if v31 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v39 = v38;
				v40 = and_r(v24, v39);
				v41 = any(&v40);
				if v41 {
					v43 = add_r(v26, splat(8u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v40, v43), 1);
					v51 = bsl_r(v40, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46)))), v26);
					if v41 {
						v54 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v40, v54, v51);
						continue 'l1;
					} else {
						v29 = v51;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `phase_pscan`, called.
pub(super) unsafe fn i3322cf59f8a6a6b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v51: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v98: R<2>;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v89: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v25)) {
			(v28, v29, v30) = (0u32, splat(v11 as u32), splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v31 = add_r(splat(v28 as u32), a2);
					v33 = clt_r(v31, splat(v25 as u32));
					v34 = and_r(v3, v33);
					v35 = bic_r(v3, v33);
					v36 = mul_r(splat(4u32 as u32), v31);
					v37 = add_r(splat(v19 as u32), v36);
					v40 = ld_u32(base_on(&v34, 0u64.wrapping_add((v17 as u64))), ix_on(v34, v37), 1);
					v42 = bsl_r(v35, splat(0u32 as u32), bsl_r(v34, v40, v29));
					v43 = fla((cx.fp as u64).wrapping_add(4608), 8);
					v44 = fla((cx.fp as u64).wrapping_add(4864), 8);
					i2d6edd3511e88b5c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v3, v42, a2, a3, a4);
					v46 = fla((cx.fp as u64).wrapping_add(8704), 8);
					cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(8704), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(4864), &v3, 8);
					v49 = any(&v34);
					if v49 {
						'b12: {
							v61 = cne_r(v42, splat(0u32 as u32));
							v62 = and_r(v34, v61);
							v63 = any(&v62);
							if v63 {
								v71 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
								v74 = add_r(splat(v21 as u32), mul_r(splat(4u32 as u32), add_r(v30, v71)));
								{ let i = words2(v74); stj_u32(v62, v31, |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b12;
							} else {
								break 'b12;
							}
						}
						v80 = add_r(splat(v23 as u32), v36);
						v82 = add64(splat64(v17 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
						v83 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
						{ let i = words2(v80); stj_u32(v34, sub_r(add_r(add_r(v30, v83), v42), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v66 = fla((cx.fp as u64).wrapping_add(4612), 8);
				v67 = ld_u32(((cx.fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
				v68 = add_r(v30, v67);
				v69 = any(&v3);
				if v69 {
					v89 = v28.wrapping_add(a3);
					if v69 {
						if ((v89 < v25)) {
							(v28, v29, v30) = (v89, v42, v68);
							continue 'l3;
						} else {
							v51 = v68;
							break 'b4;
						}
					} else {
						v51 = v68;
						break 'b4;
					}
				} else {
					v51 = v68;
					break 'b4;
				}
			}
		} else {
			v51 = splat(0u32 as u32);
			break 'b4;
		}
	}
	v53 = cne_r(a2, splat(0u32 as u32));
	v54 = and_r(v3, v53);
	v55 = bic_r(v3, v54);
	v56 = any(&v55);
	if v56 {
		v98 = add_r(splat(v21 as u32), mul_r(splat(4u32 as u32), v51));
		stg_u32_o((0u64.wrapping_add((v17 as u64))) as *mut u8, v98, 1, v55, splat(v25 as u32));
		(((v17.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v55)] as u32));
		v105 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v106 = (v105 as u32);
		v107 = (words2(v51)[first(&v55) & 7] as u32);
		v108 = ia354d1f9e3b88196(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v55, a1, a5, 1u32, v106, v107);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_count_items_n`, called.
pub(super) unsafe fn i33883f14a6e7c0e8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u64;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(14080);
	i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v10 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v13 = (((v8.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
	v17 = (cx.fp as u64).wrapping_add(22784);
	i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v13);
	v19 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
	v22 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v23 = (((v14 as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	return v22;
}

/// `rr_leaf`, called.
pub(super) unsafe fn i3394e070ca2cba29(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = i80097852a61c8fac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = i1b98a8cd70037167(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `wv_first`, called.
pub(super) unsafe fn i33cc48e02559cc2f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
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
					v29 = i1b98a8cd70037167(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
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

/// `merge_xpasses_items_n`, called.
pub(super) unsafe fn i33f1de7a7e8c3888(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (cx.fp as u64).wrapping_add(25088);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				v56 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (cx.fp as u64).wrapping_add(32000);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `phase_enckeys`, called.
pub(super) unsafe fn i33ff54b08dee9b24(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v7: u32;
	let mut v13: i64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: i64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v83: u64;
	let mut v85: i64;
	let mut v86: R<4>;
	let mut v89: u64;
	let mut v93: u64;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v119: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v222: R<2>;
	v3 = k;
	v7 = 0u32;
	v13 = 0i64;
	v27 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v28 = a0.wrapping_add(240u64);
	v29 = (((v28 as u64)) as *const u64).read_unaligned();
	v30 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(splat(v27 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v31 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(splat(v27 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v32 = and_r(v31, splat(1));
	v33 = R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-1))));
	v34 = fla((cx.fp as u64).wrapping_add(12288), 32);
	v35 = fla((cx.fp as u64).wrapping_add(13312), 32);
	id3167e0f50fc3097(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v28, v33, v32);
	v37 = fla((cx.fp as u64).wrapping_add(26624), 32);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v3, 32);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v42 = mul_r(v30, splat(128u32 as u32));
	v43 = add_r(v42, splat(128u32 as u32));
	v45 = clt_r(v41, v43);
	v46 = bic_r(v3, v45);
	v47 = bsl_r(v46, v43, v41);
	v49 = cge_r(v42, v47);
	v50 = and_r(v3, v49);
	v51 = bic_r(v3, v50);
	v52 = any(&v51);
	if v52 {
		'b5: {
			v54 = i91d19e147dcce9d2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v51, splat64(a0 as u64), v34, splat(0u32 as u32));
			v56 = i91d19e147dcce9d2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v51, splat64(a0 as u64), v34, sub_r(v41, splat(1u32 as u32)));
			v57 = i25849a5edc5f2b78(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v51, v54, v56, v41);
			v58 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v60 = cgt_r(v42, splat(0u32 as u32));
			v61 = and_r(v51, v60);
			v62 = bic_r(v51, v60);
			v63 = any(&v61);
			if v63 {
				v67 = i91d19e147dcce9d2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, splat64(a0 as u64), v34, sub_r(v42, splat(1u32 as u32)));
				v70 = v67;
				break 'b5;
			} else {
				v70 = splat64(v13 as u64);
				break 'b5;
			}
		}
		v71 = bsl_w(v62, splat64((0i64 as i64) as u64), v70);
		v72 = fla((cx.fp as u64).wrapping_add(16128), 16);
		v73 = (!0u64);
		v74 = (cx.fp as u64).wrapping_add(22016);
		v75 = v74.wrapping_add(0u64);
		(((v75 as u64)) as *mut u64).write_unaligned(v73);
		v77 = v74.wrapping_add(8u64);
		(((v77 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v79 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::copy((v74 as u64) as *const u8, (v79 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 16), [(v79 as u64); 8], &v51, 16);
		v83 = (((v79.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v85 = (((v79.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v86 = fla((cx.fp as u64).wrapping_add(17152), 16);
		(((v75 as u64)) as *mut u64).write_unaligned(0u64);
		(((v77 as u64)) as *mut i64).write_unaligned(v58);
		v89 = (cx.fp as u64).wrapping_add(17664);
		core::ptr::copy((v74 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17152), iota(0), 16), [(v89 as u64); 8], &v51, 16);
		v93 = (((v89.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v95 = (((v89.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v51, v42, splat64((9223372036854775807i64 as i64) as u64), splat64(v13 as u64), splat64(v58 as u64), splat64(v13 as u64), v71, splat(v7 as u32), splat(0u32 as u32), splat64(v83 as u64), splat64(v85 as u64), splat64(v93 as u64), splat64(v95 as u64));
		'l6: loop {
			'b11: {
				v110 = any(&v97);
				if v110 {
					v160 = clt_r(v98, v47);
					v161 = and_r(v97, v160);
					v162 = any(&v161);
					if v162 {
						v165 = i3661c8e33cc0a5a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, a0, v34, v98);
						v167 = lt64s(v165, v99);
						v168 = and_r(v161, v167);
						v169 = bic_r(v161, v167);
						v171 = bsl_w(v169, v99, bsl_w(v168, v165, v100));
						v172 = bsl_w(v161, v171, v99);
						v174 = lt64s(v101, v165);
						v175 = and_r(v161, v174);
						v176 = bic_r(v161, v174);
						v178 = bsl_w(v176, v101, bsl_w(v175, v165, v102));
						v179 = bsl_w(v161, v178, v101);
						v180 = ceq_r(v98, splat(0u32 as u32));
						v183 = orr_r(v180, ne64(v165, v103));
						v184 = and_r(v161, v183);
						v185 = bic_r(v161, v183);
						v187 = bsl_r(v185, splat(0u32 as u32), bsl_r(v184, splat(1u32 as u32), v104));
						v189 = bsl_r(v161, add_r(v105, v187), v105);
						v190 = bsl_w(v161, v165, v103);
						v191 = fla((cx.fp as u64).wrapping_add(18944), 16);
						v192 = fla((cx.fp as u64).wrapping_add(19456), 16);
						ibe67e3a52774da2a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, v165, v54, v98, v57);
						v194 = fla((cx.fp as u64).wrapping_add(26112), 16);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(26112), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v161, 16);
						v197 = fla((cx.fp as u64).wrapping_add(19968), 16);
						i6d3503e18808ea94(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, v72, v191);
						v199 = fla((cx.fp as u64).wrapping_add(23040), 16);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(23040), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(19968), &v161, 16);
						v203 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v205 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v206 = bsl_w(v161, v203, v106);
						v207 = bsl_w(v161, v205, v107);
						v208 = fla((cx.fp as u64).wrapping_add(20480), 16);
						i7c4f232aaf4ba584(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, v86, v191);
						cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(23040), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(20480), &v161, 16);
						v213 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v161, v213, v108);
						v217 = bsl_w(v161, v215, v109);
						v218 = bic_r(v161, v50);
						v219 = any(&v218);
						if v219 {
							v222 = add_r(v98, splat(1u32 as u32));
							(v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v218, v222, v172, v171, v179, v178, v190, v187, v189, v206, v207, v216, v217);
							continue 'l6;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v172, v179, v206, v207, v216, v217, v189);
							break 'b11;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v99, v101, v106, v107, v108, v109, v105);
						break 'b11;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v99, v101, v106, v107, v108, v109, v105);
					break 'b11;
				}
			}
			v119 = (cx.fp as u64).wrapping_add(21504);
			core::ptr::copy((v28 as u64) as *const u8, (v119 as u64) as *mut u8, 104);
			v121 = (cx.fp as u64).wrapping_add(21548);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v32);
			v125 = (cx.fp as u64).wrapping_add(21596);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(v122 as u32), mul_r(add_r(mul_r(v124, splat(v126 as u32)), v30), splat(64u32 as u32)));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v130, 1, v51, v112);
			v134 = add_r(v130, splat(8u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v134, 1, v51, v113);
			v138 = add_r(v130, splat(16u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v138, 1, v51, v114);
			v142 = add_r(v130, splat(24u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v142, 1, v51, v115);
			v146 = add_r(v130, splat(32u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v146, 1, v51, v116);
			v150 = add_r(v130, splat(40u32 as u32));
			stg_u64_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v150, 1, v51, v117);
			v154 = add_r(v130, splat(56u32 as u32));
			stg_u32_o((0u64.wrapping_add((v29 as u64))) as *mut u8, v154, 1, v51, v118);
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_args`, called.
pub(super) unsafe fn i3408faa826260a67(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(32u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i1b98a8cd70037167(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i6f44583e36b113b1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(168u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i980e0edeec4fbdea(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = id7df7864b7a1f354(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = ie6c3b8921af21170(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i341262be92540b85(cx: Cx) {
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
	i3c3b11ce43ee99c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_written`, called.
pub(super) unsafe fn i348dd44e89e8ae42(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `own_get`, called.
pub(super) unsafe fn i349008cabcd8a766(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = i074d390d5735c5b7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i7cbbd15ab5fc8bee(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, v35, add_r(v37, splat(40u32 as u32)), a1, splat(a2 as u32));
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe fn i34db420003ca9aa4(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i34f2c536ad955438(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 2])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<2, 4>(cat_w(v57, R([vdupq_n_u32(0); 2]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 2]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i9a28ae0467230448(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i351dca0ead6e6460(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

