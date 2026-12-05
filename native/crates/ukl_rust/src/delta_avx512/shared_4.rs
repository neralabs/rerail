//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ix_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e43672447f796c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = iee1281b472827f01(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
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

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e6d23614cb83cd9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f01be845226e3ce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = idd0647903b3d84b6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, v10, a2);
			i6743dcd88074d0ec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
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

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f0d4a22d066b88b(cx: Cx) {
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
	i012105389150f016(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f16019d46483f3a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v26, a0, a1);
					v42 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					ice94858dbd2029a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0);
					v54 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words1(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words1(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f92df9da0e40081(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b3: {
		v2 = k;
		v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
		v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
		cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
		v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
		v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
		idf24261849d5900e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
		cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
		cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((cx.fp as u64).wrapping_add(25188), 104);
			v52 = ld_u32(((cx.fp as u64).wrapping_add(25188)) as *const u8, iota(0), 104);
			v54 = cne_r(v52, splat(0u32 as u32));
			v55 = and_r(v48, v54);
			v56 = bic_r(v48, v54);
			v57 = ld_u64(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 104);
			v58 = fla((cx.fp as u64).wrapping_add(25148), 104);
			v59 = ld_u32(((cx.fp as u64).wrapping_add(25148)) as *const u8, iota(0), 104);
			v63 = lda_u32(add64(v57, cat_w(add_r(v59, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
			v65 = bsl_r(v48, bsl_r(v56, splat(0u32 as u32), v63), splat(0u32 as u32));
			v68 = v65;
			break 'b3;
		} else {
			v68 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v68;
}

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f974b55c126e485(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: u32;
	v0 = k;
	v15 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (cx.fp as u64).wrapping_add(7424);
	core::ptr::write_bytes((v23 as u64) as *mut u8, 0, 12);
	(((v23 as u64)) as *mut u32).write_unaligned(v15);
	v26 = (cx.fp as u64).wrapping_add(7428);
	(((v26 as u64)) as *mut u32).write_unaligned(v17);
	v28 = (cx.fp as u64).wrapping_add(7432);
	(((v28 as u64)) as *mut u32).write_unaligned(v19);
	(v31, v32) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v33 = any(&v0);
			if v33 {
				v35 = 0u32;
				'l4: loop {
					v36 = fla((cx.fp as u64).wrapping_add(8448), 32);
					v38 = ((v35 as u64)).wrapping_mul(8u64);
					v39 = add64(v36, splat64(v38 as u64));
					v40 = (v20 as u32);
					v44 = (((v23.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v45 = v44.wrapping_add(v35);
					v46 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v40, a2);
					v47 = fla((cx.fp as u64).wrapping_add(17152), 80);
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v46);
					v49 = fla((cx.fp as u64).wrapping_add(29184), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
					v51 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v47, a2, splat(v45 as u32));
					{ let i = words1(iota(0)); stj_u64(v0, v51, |j| (((cx.fp as u64).wrapping_add(8448).wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v33 {
						v64 = v35.wrapping_add(1u32);
						if v33 {
							if ((v64 < 4u32)) {
								v35 = v64;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v54 = (v22 as u32);
			v55 = fla((cx.fp as u64).wrapping_add(8448), 32);
			v56 = fla((cx.fp as u64).wrapping_add(9472), 12);
			v57 = i110a3187e5a54100(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, splat64(a0 as u64), splat(v54 as u32), v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v74 = bsl_r(v59, orr_r(v32, splat(1u32.wrapping_shl(v31 as u32) as u32)), v32);
				v77 = add64(a3, splat64((((v31 as u64)).wrapping_mul(4u64)) as u64));
				v78 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				sta_u32(v77, v59, v78);
				v82 = v74;
				break 'b12;
			} else {
				v82 = v32;
				break 'b12;
			}
		}
		if v33 {
			v84 = v31.wrapping_add(1u32);
			if v33 {
				if ((v84 < 3u32)) {
					(v31, v32) = (v84, v82);
					continue 'l1;
				} else {
					return v82;
				}
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10850742efff27bd(cx: Cx) {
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
	ifa725b0385a44783(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i109a3d7921923a27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v147: R<1>;
	let mut v199: bool;
	let mut v164: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v201: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v249: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 16], &v69, 176);
					v77 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words1(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 16], &v69, 48);
					v87 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v69, 256);
					v89 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v69, 256);
					v91 = i4c9a84f78fa7d166(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v110 = fla((cx.fp as u64).wrapping_add(23808), 168);
					ibb85d01645621b28(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v98, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v182 = i31981bd7d97625ae(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
										v183 = lo::<1, 2>(v182);
										v185 = lo::<1, 2>(shr64(v182, (32u64 as u32) % 64));
										v186 = i71edc3af82815b4f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v185, v183);
										(v195, v196, v197, v198) = (v98, v186, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v199 = any(&v195);
												if v199 {
													v204 = cne_r(v196, splat(4294967295u32 as u32));
													v205 = and_r(v195, v204);
													v206 = any(&v205);
													if v206 {
														v209 = i55fa1eecb373eb21(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v205, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9, v196);
														v210 = v209;
														v211 = and_r(v205, v210);
														v212 = bsl_r(v211, splat(if true { u32::MAX } else { 0 }), v197);
														v213 = orr_r(v198, v211);
														v214 = bic_r(v205, v213);
														v215 = bic_r(v214, v96);
														v216 = any(&v215);
														if v216 {
															v219 = i36504d53926f6a7a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v215, v109, v185, v183, v196);
															v220 = bsl_r(v215, v219, v196);
															(v195, v196, v197, v198) = (v215, v220, v212, v213);
															continue 'l29;
														} else {
															v201 = v212;
															break 'b42;
														}
													} else {
														v201 = v197;
														break 'b42;
													}
												} else {
													v201 = v197;
													break 'b42;
												}
											}
											if v99 {
												v223 = and_r(v201, splat(1));
												v224 = add_r(a9, splat(12u32 as u32));
												v227 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v224), 1);
												v233 = cne_r(v223, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v227.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v234 = bic_r(v98, v233);
												v235 = bsl_r(v234, splat(0u32 as u32), splat(1u32 as u32));
												v193 = v235;
												break 'b30;
											} else {
												v193 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v188 = i05a6abd327a7fc85(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
										v189 = v188;
										v190 = bic_r(v98, v189);
										v191 = bsl_r(v190, splat(0u32 as u32), splat(1u32 as u32));
										v193 = v191;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v238 = ceq_r(v193, splat(1u32 as u32));
										v241 = and_r(v238, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v242 = and_r(v98, v241);
										v243 = any(&v242);
										if v243 {
											if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v249 = bsl_r(v98, v193, v97);
									v73 = v249;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = i31981bd7d97625ae(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
				v131 = lo::<1, 2>(v130);
				v133 = lo::<1, 2>(shr64(v130, (32u64 as u32) % 64));
				v134 = i71edc3af82815b4f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = i55fa1eecb373eb21(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												ie7ae27ee368f393c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a7, a8, a11, add_r(a12, v143), (1i64 as i32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = i36504d53926f6a7a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									v176 = bsl_r(v165, v175, v142);
									(v141, v142, v143) = (v165, v176, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ac28a3a8a6ea9c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5) & 15] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i4b3f522a4906baf6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla((cx.fp as u64).wrapping_add(768), 24);
					v41 = fla((cx.fp as u64).wrapping_add(1536), 24);
					v42 = (l64(a0)[first(&v33) & 15] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						i2c2e0e5496e0416e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					} else {
						id4f549cf0d42c260(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v33, 24);
				v58 = fla((cx.fp as u64).wrapping_add(776), 24);
				v59 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
				v60 = fla((cx.fp as u64).wrapping_add(780), 24);
				v61 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 1]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 1]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 1]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = ia063e3f1bbec558e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10bf2097af403e40(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	v6 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v15 = false;
	(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v10 as u32), v11, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v17);
			if v26 {
				v32 = cne_r(v18, splat(4294967295u32 as u32));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v33, a0, v18);
						v39 = lda_u32(add64(v37, splat64(328u64 as u64)), v33);
						v41 = bsl_r(v33, ceq_r(v39, splat(810440018u32 as u32)), v19);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v48 = i2321f89629675331(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v44, v37);
							v50 = bsl_r(v44, add_r(v20, v48), v21);
							v51 = orr_r(v22, v44);
							(v54, v55) = (v51, v50);
							break 'b9;
						} else {
							(v54, v55) = (v22, v21);
							break 'b9;
						}
					}
					v56 = bic_r(v33, v54);
					v57 = any(&v56);
					if v57 {
						v60 = lda_u32(add64(v37, splat64(336u64 as u64)), v56);
						v62 = lda_u32(add64(v37, splat64(332u64 as u64)), v56);
						v64 = clt_r(v60, v62);
						v65 = and_r(v56, v64);
						v66 = bic_r(v56, v64);
						v68 = bsl_r(v66, v62, bsl_r(v65, v60, v23));
						v69 = bsl_r(v56, v68, v24);
						v71 = bsl_r(v56, add_r(v20, v69), v20);
						v73 = lda_u32(add64(v37, splat64(64u64 as u64)), v56);
						v74 = ceq_r(v73, splat(809911634u32 as u32));
						v75 = v74;
						v76 = and_r(v56, v75);
						v78 = lda_u32(add64(v37, splat64(68u64 as u64)), v76);
						v81 = and_r(v74, cgt_r(v78, splat(0u32 as u32)));
						v82 = and_r(v56, v81);
						v83 = bic_r(v56, v81);
						v85 = lda_u32(add64(v37, splat64(72u64 as u64)), v82);
						v87 = bsl_r(v83, splat(4294967295u32 as u32), bsl_r(v82, v85, v25));
						v88 = bsl_r(v56, v87, v18);
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v88, v41, v71, v55, v54, v68, v69, v87);
						continue 'l1;
					} else {
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v18, v41, v20, v55, v54, v23, v24, v25);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = bic_r(v6, v22);
		return bsl_r(v28, v20, v21);
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110a3187e5a54100(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v83: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v131: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = 0i64;
		v19 = (l64(a0)[first(&v3) & 15] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = (l64(a2)[first(&v3) & 15] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a3)[first(&v3) & 15] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = fla((cx.fp as u64).wrapping_add(6400), 352);
				v37 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v38 = fla((cx.fp as u64).wrapping_add(17664), 352);
				v39 = any(&v22);
				if v39 {
					ia5d5610e901ff77f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v37);
					v46 = fla((cx.fp as u64).wrapping_add(59392), 352);
					cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
					break 'b6;
				} else {
					i84f43b044f1c257b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19, a1, 0u32, v37);
					v50 = fla((cx.fp as u64).wrapping_add(59392), 352);
					cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
			v54 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v35);
			(v56, v57, v58, v59, v60, v61, v62, v63) = (v3, v54, splat64(v18 as u64), v8, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v64 = any(&v56);
					if v64 {
						v72 = cne_r(v57, splat(4294967295u32 as u32));
						v73 = and_r(v56, v72);
						v74 = any(&v73);
						if v74 {
							(v79, v80, v81, v82) = (v73, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v58);
							'l13: loop {
								'b18: {
									v83 = any(&v79);
									if v83 {
										v97 = and_r(clt_r(v80, splat(4u32 as u32)), v81);
										v98 = and_r(v79, v97);
										v99 = any(&v98);
										if v99 {
											'b23: {
												v102 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, a0, a1, v57);
												v103 = fla((cx.fp as u64).wrapping_add(36608), 80);
												v104 = (l64(a0)[first(&v98) & 15] as u64);
												v106 = eq64(a0, splat64(v104 as u64));
												v107 = bic_r(v98, v106);
												v108 = any(&v107);
												if v108 {
													i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, a0, v102);
													v112 = fla((cx.fp as u64).wrapping_add(48640), 80);
													cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v98, 80);
													break 'b23;
												} else {
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, v104, v102);
													v116 = fla((cx.fp as u64).wrapping_add(48640), 80);
													cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v98, 80);
													break 'b23;
												}
											}
											v119 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, v103, v57, v80);
											v120 = bsl_w(v98, v119, v82);
											v124 = lda_u64(add64(a2, mul64(cat_w(v80, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v98);
											v126 = bsl_r(v98, eq64(v120, v124), v81);
											v127 = bic_r(v98, v59);
											v128 = any(&v127);
											if v128 {
												v131 = bsl_r(v127, add_r(v80, splat(1u32 as u32)), v80);
												(v79, v80, v81, v82) = (v127, v131, v126, v120);
												continue 'l13;
											} else {
												(v85, v86) = (v126, v120);
												break 'b18;
											}
										} else {
											(v85, v86) = (v81, v82);
											break 'b18;
										}
									} else {
										(v85, v86) = (v81, v82);
										break 'b18;
									}
								}
								'b26: {
									v87 = bic_r(v73, v59);
									v89 = ceq_r(v85, R([vdupq_n_u32(0); 1]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v59);
									v93 = any(&v92);
									if v93 {
										'b29: {
											v134 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, a1, v57);
											v135 = fla((cx.fp as u64).wrapping_add(36608), 80);
											v136 = (l64(a0)[first(&v92) & 15] as u64);
											v138 = eq64(a0, splat64(v136 as u64));
											v139 = bic_r(v92, v138);
											v140 = any(&v139);
											if v140 {
												i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, v134);
												v152 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v92, 80);
												break 'b29;
											} else {
												idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v136, v134);
												v156 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v92, 80);
												break 'b29;
											}
										}
										'b34: {
											v159 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v135, v57, splat(4u32 as u32));
											v160 = bsl_w(v92, v159, v60);
											sta_u32(a3, v92, (lo::<1, 2>(v160)));
											v163 = add64(a3, splat64(4u64 as u64));
											v164 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, a1, v57);
											if v140 {
												i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, v164);
												v167 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v92, 80);
												break 'b34;
											} else {
												idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v136, v164);
												v171 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v92, 80);
												break 'b34;
											}
										}
										'b37: {
											v174 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v135, v57, splat(5u32 as u32));
											v175 = bsl_w(v92, v174, v61);
											sta_u32(v163, v92, (lo::<1, 2>(v175)));
											v178 = add64(a3, splat64(8u64 as u64));
											v179 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, a1, v57);
											if v140 {
												i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, v179);
												v182 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v92, 80);
												break 'b37;
											} else {
												idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v136, v179);
												v186 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v92, 80);
												break 'b37;
											}
										}
										v189 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v135, v57, splat(6u32 as u32));
										v190 = bsl_w(v92, v189, v62);
										sta_u32(v178, v92, (lo::<1, 2>(v190)));
										v193 = bsl_r(v92, splat(if true { u32::MAX } else { 0 }), v63);
										v194 = orr_r(v59, v92);
										(v143, v144, v145, v146, v147) = (v194, v160, v175, v190, v193);
										break 'b26;
									} else {
										(v143, v144, v145, v146, v147) = (v59, v60, v61, v62, v63);
										break 'b26;
									}
								}
								v148 = bic_r(v73, v143);
								v149 = any(&v148);
								if v149 {
									v196 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v148, v35);
									v197 = bsl_r(v148, v196, v57);
									(v56, v57, v58, v59, v60, v61, v62, v63) = (v148, v197, v86, v143, v144, v145, v146, v147);
									continue 'l7;
								} else {
									(v66, v67) = (v143, v147);
									break 'b12;
								}
							}
						} else {
							(v66, v67) = (v59, v63);
							break 'b12;
						}
					} else {
						(v66, v67) = (v59, v63);
						break 'b12;
					}
				}
				v68 = bic_r(v3, v66);
				v69 = bsl_r(v68, splat(if false { u32::MAX } else { 0 }), v67);
				v43 = v69;
				break 'b5;
			}
		} else {
			v41 = ic01a72b2ec4b1c93(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, a1, v23, v28);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110c52f45067ed6f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = i6375eb2141ac3c00(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1110f52440d92085(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = i2d1d29aaa3acd1f2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11187666147dddf0(cx: Cx) {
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
	i2951a0484eaf767d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_length`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1141c451e0b56807(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ifeb2945ae28a2716(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i1500f6ad60d48065(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i18d6eddc0463d72a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1145974aff0d9337(cx: Cx) {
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
	i39242d82abac8990(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1201cf1928e861de(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v107: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i799318e416552bfa(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v107 = bsl_r(v91, and_r(add_r(v56, splat(1u32 as u32)), v37), v56);
			if v92 {
				(v55, v56, v57, v58) = (v91, v107, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12b8dff39e5770fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v37: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v97: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v72: R<1>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v12); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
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

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12ccd4737ce9ea12(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(99840);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v111 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v65, v68, false);
				v113 = fla((cx.fp as u64).wrapping_add(102400), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(102400), &v98, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v98, 208);
				v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(86016), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(86016), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v131 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(82944), 64);
				cpyb((cx.fp as u64).wrapping_add(82944), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(82944)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(40960), 104);
				idf24261849d5900e(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v132, v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(108544), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(108544), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v98, 104);
				v143 = fla((cx.fp as u64).wrapping_add(82944), 208);
				cpyb((cx.fp as u64).wrapping_add(82944), (cx.fp as u64).wrapping_add(19968), &v98, 208);
				v145 = fla((cx.fp as u64).wrapping_add(83128), 208);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(83128)) as *const u8, iota(0), 208);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v98);
				v151 = clt_r(v79, add_r(v148, splat(8u32 as u32)));
				v152 = and_r(v98, v151);
				v153 = any(&v152);
				if v153 {
					v156 = fla((cx.fp as u64).wrapping_add(44288), 280);
					i623c39da58ec459c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v152, v110, v128);
					v158 = fla((cx.fp as u64).wrapping_add(107008), 280);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(107008), &v152, 280);
					i998c0fe5c3b39e4c(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v152, v128, v129, v156, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v163 = fla((cx.fp as u64).wrapping_add(53248), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
			v165 = fla((cx.fp as u64).wrapping_add(98304), 216);
			cpyb((cx.fp as u64).wrapping_add(53248), (cx.fp as u64).wrapping_add(98304), &v98, 216);
			v167 = ld_u32(((cx.fp as u64).wrapping_add(53248)) as *const u8, iota(0), 216);
			v168 = fla((cx.fp as u64).wrapping_add(60160), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(60160), (cx.fp as u64).wrapping_add(98304), &v98, 216);
			v172 = ld_u32(((cx.fp as u64).wrapping_add(60160).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v173 = add_r(v167, v172);
			cpyb((cx.fp as u64).wrapping_add(82944), (cx.fp as u64).wrapping_add(33280), &v98, 64);
			v175 = ld_u64(((cx.fp as u64).wrapping_add(82944)) as *const u8, iota(0), 64);
			v177 = lda_u32(add64(v175, splat64(4u64 as u64)), v98);
			v180 = clt_r(v79, mul_r(v173, v177));
			v181 = and_r(v98, v180);
			v182 = any(&v181);
			if v182 {
				v184 = fla((cx.fp as u64).wrapping_add(67072), 472);
				ib64ee85944fde92a(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v181, v110, v128);
				v186 = fla((cx.fp as u64).wrapping_add(119808), 472);
				cpyb((cx.fp as u64).wrapping_add(67072), (cx.fp as u64).wrapping_add(119808), &v181, 472);
				v188 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v189 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v190 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v191 = fla((cx.fp as u64).wrapping_add(37660), 104);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(37660)) as *const u8, iota(0), 104);
				v194 = lda_u32(add64(v188, splat64(36u64 as u64)), v181);
				v196 = cne_r(v194, splat(0u32 as u32));
				v197 = bic_r(v181, v196);
				i0693d7cc04a86cae(Cx { fp: cx.fp.wrapping_add(82944), ..cx }, v181, v128, v129, v184, bsl_r(v197, v190, v192), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12dcaf0be483ae5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v50: u64;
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
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u64;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: R<1>;
	v10 = k;
	v50 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(16u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v61, v146);
				v148 = iad7a998fc798ab4d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v122, v147, v125, v89, v135, 1u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = (cx.fp as u64).wrapping_add(22784);
						i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
						v170 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 48);
						core::ptr::copy((v168 as u64) as *const u8, (v157 as u64) as *mut u8, 48);
						v173 = id1fcd42635dfde85(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v122, v125, v89, v135);
						v174 = v173;
						v175 = and_r(v153, v174);
						v176 = bic_r(v153, v174);
						v177 = any(&v175);
						if v177 {
							v181 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v61, v181);
							v185 = v182;
							break 'b17;
						} else {
							v185 = v50;
							break 'b17;
						}
					}
					'b20: {
						v186 = any(&v176);
						if v186 {
							v189 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v61, v189);
							v191 = bsl_w(v176, splat64(v190 as u64), splat64(v185 as u64));
							v194 = v191;
							break 'b20;
						} else {
							v194 = splat64(v185 as u64);
							break 'b20;
						}
					}
					v196 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v196);
					v199 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v200 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v199);
					v201 = (((v145 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v201);
					v203 = (((v158 as u64)) as *const u32).read_unaligned();
					v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v203);
					v206 = i9a789c79bc31cff3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v197 as u64), splat64(v200 as u64), splat64(v202 as u64), splat64(v204 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 1u32, v194, and_r(v134, splat(268435455u32 as u32)));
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
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13189c388bb58d1c(cx: Cx) {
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
	i5d57e0ea49466896(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1338c6a7d2fa28b1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i135f77c08db895f1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v9 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
	v11 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v14 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v20 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
	v27 = fla((cx.fp as u64).wrapping_add(25600), 64);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v29 = ld_u64(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 64);
	v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v2);
	v33 = cne_r(v31, splat(0u32 as u32));
	v34 = bic_r(v2, v33);
	v35 = fla((cx.fp as u64).wrapping_add(20748), 64);
	v36 = ld_u32(((cx.fp as u64).wrapping_add(20748)) as *const u8, iota(0), 64);
	return bsl_r(v34, v36, splat(0u32 as u32));
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13e56a98e35fa586(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: i32, a5: R<1>, a6: R<1>) {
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
	let mut v44: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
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
						v66 = 0u32;
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v64 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v57.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words1(v34); stj_u32(v2, splat((((((v44 as i32)).wrapping_mul(a4)) as u32)) as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

