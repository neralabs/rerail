//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59bd0a8552a020d8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u32;
	let mut v72: bool;
	let mut v79: bool;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20992), v5);
	v50 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v5, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v57 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v5, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v71 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v72 = (v71 != 0u32);
			if v72 {
				v79 = v72;
				break 'b5;
			} else {
				v76 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v77 = (v76 != 0u32);
				v79 = v77;
				break 'b5;
			}
		}
		if v79 {
			return ;
		} else {
			v84 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v89 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v84, splat(v89 as u32));
			v92 = and_r(v5, v91);
			v93 = bic_r(v5, v92);
			v94 = any(&v93);
			if v94 {
				v97 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v98 = i3da52405010071fc(cx, fp.wrapping_add(20992), v93, v47, v97);
				v99 = mul_r(splat(8u32 as u32), v84);
				v102 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v99, splat(5u32 as u32))));
				v105 = ldg_u32_o((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v93, v102), 1);
				v107 = ceq_r(v105, splat(1u32 as u32));
				v108 = and_r(v93, v107);
				v109 = any(&v108);
				if v109 {
					v112 = v98.wrapping_add(372u64);
					v115 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v99, splat(4u32 as u32))));
					v118 = ldg_u32_o((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v108, v115), 1);
					{ let b = bits(&v108); let xs = words1(sub_r(splat(4294967295u32 as u32), v118)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v112 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c653ec275f8b8a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words1(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words1(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v39, 1, v0, splat(a5 as u32));
	v43 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v0, splat(a4 as u32));
	i09e7c3aaf348ac70(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dd7146e4432b86(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = ie7f1d3052b5e8446(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
				v12 = fla((fp as u64).wrapping_add(6400), 80);
				if v9 {
					ibf8242a6f9f59cd7(cx, fp.wrapping_add(9728), v0, a0, v11);
					v19 = fla((fp as u64).wrapping_add(18432), 80);
					cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				} else {
					iab01d58d32b19110(cx, fp.wrapping_add(9728), v0, v5, v11);
					v23 = fla((fp as u64).wrapping_add(18432), 80);
					cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				}
			}
			v26 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(9728), v0, v12, a2, a3);
			v16 = v26;
			break 'b5;
		} else {
			v14 = i71f9f898b0451e24(cx, fp.wrapping_add(0), v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a1bc18d2fd91260(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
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
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a25ad523a053a5b(cx: Cx) {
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
	i461340c176f252bb(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a70367540d01442(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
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
		v14 = (l64(a0)[first(&v5) & 7] as u64);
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
			v34 = icd71efc386037b86(cx, fp.wrapping_add(0), v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a7c28052dc55011(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = l64(a0); let xs = words1(v8); let ys = words1(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8a9c0d91b3f710(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ibcc5089fb8795de6(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = i02d86fa48db2ddff(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i6ac374be3881b8d4(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8a9ef419bcf103(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a931607139a80c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i6c8307ce4e80357b(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = i80d60ece612cdf63(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a998ee151fdff86(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ab541fc59ceb321(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: u64;
	let mut v95: u64;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((fp as u64).wrapping_add(13568), 4);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i4a1f9d4b25fa4ad7(cx, fp.wrapping_add(16896), v1, a1, a4);
			v25 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			ie4df04c15eadeed5(cx, fp.wrapping_add(16896), v1, v18, a4);
			v29 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v35 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v37 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v39 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v41 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v43 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v44 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ieedf3b0a2caaa61f(cx, fp.wrapping_add(16896), v1, a0, a1, v33);
	{ let v: R<2> = v46; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v48 = fla((fp as u64).wrapping_add(14592), 4);
	v49 = id116b39b191f04e1(cx, fp.wrapping_add(16896), v1, a1, a2, v35);
	v50 = id116b39b191f04e1(cx, fp.wrapping_add(16896), v1, a1, a2, v33);
	{ let v: R<2> = sub64(v49, v50); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v54 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<2> = cat_w(v39, R([vdupq_n_u32(0); 1])); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v57 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<2> = cat_w(v41, R([vdupq_n_u32(0); 1])); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v60 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<2> = cat_w(v37, R([vdupq_n_u32(0); 1])); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v63 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<2> = cat_w(v43, R([vdupq_n_u32(0); 1])); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<1, 2>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v95 = v72.wrapping_shl(5u64 as u32);
		v74 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = i0b5f34731f002ee9(cx, fp.wrapping_add(18944), v1, a3, v75, a4, v67, v74);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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

/// `ch_shared`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5abc33d65145e37e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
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
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<1>;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(7936), 376);
			v22 = fla((fp as u64).wrapping_add(40192), 376);
			v23 = (fp as u64).wrapping_add(52224);
			i8c352619892a71d7(cx, fp.wrapping_add(76800), v3, a0, v17);
			v25 = (fp as u64).wrapping_add(94720);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v23 as u64); 8], &v3, 376);
			v28 = fla((fp as u64).wrapping_add(40496), 376);
			stj_u32(v3, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40472), 376);
			stj_u64(v3, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40456), 376);
			stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40464), 376);
			stj_u64(v3, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(64512), 376);
			cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40192), &v3, 376);
			v38 = fla((fp as u64).wrapping_add(19968), 376);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(64512), &v3, 376);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19968), &v3, 376);
			v41 = iff322a4aee70ec69(cx, fp.wrapping_add(33280), v3, v21);
			(v45, v46, v47, v48) = (v3, v41, splat(if v15 { u32::MAX } else { 0 }), v11);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = ne64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v65, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v70 = fla((fp as u64).wrapping_add(32256), 8);
									v71 = i2807b4c3b8e3c5df(cx, fp.wrapping_add(33280), v65, splat64(a0 as u64), a1, v69, v70);
									v73 = bsl_r(v65, ceq_r(v71, splat(1u32 as u32)), v63);
									v76 = v73;
									break 'b12;
								} else {
									v76 = v63;
									break 'b12;
								}
							}
							v77 = v76;
							v78 = and_r(v58, v77);
							v79 = fla((fp as u64).wrapping_add(32256), 8);
							v80 = ld64n((fp as u64).wrapping_add(32256) as u64);
							v83 = and_r(v76, eq64(v80, a4));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(if true { u32::MAX } else { 0 }), v47);
							v86 = orr_r(v48, v84);
							v87 = bic_r(v58, v86);
							v88 = any(&v87);
							if v88 {
								v90 = iff322a4aee70ec69(cx, fp.wrapping_add(33280), v87, v21);
								(v45, v46, v47, v48) = (v87, v90, v85, v86);
								continue 'l4;
							} else {
								(v51, v52) = (v86, v85);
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
				v53 = bic_r(v3, v51);
				v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `rg_read`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5abde75884ed5a30(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v24: u32;
	let mut v55: bool;
	let mut v30: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: bool;
	let mut v41: bool;
	let mut v44: bool;
	let mut v48: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v60: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v70: bool;
	let mut v75: u32;
	let mut v77: bool;
	let mut v80: bool;
	let mut v88: u32;
	let mut v92: u32;
	let mut v95: u32;
	let mut v96: bool;
	let mut v101: bool;
	let mut v99: bool;
	let mut v106: bool;
	let mut v104: bool;
	let mut v110: u32;
	let mut v112: u32;
	let mut v118: u32;
	let mut v120: bool;
	let mut v127: u32;
	let mut v137: u32;
	let mut v144: u32;
	let mut v153: u32;
	'b3: {
		v3 = k;
		v24 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 == 4294967295u32)) {
			v55 = false;
			break 'b3;
		} else {
			v30 = (((a0.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 != 5u32)) {
				v55 = false;
				break 'b3;
			} else {
				'b8: {
					v37 = (((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = (v37 & 255u32);
					v39 = (v38 >= 2u32);
					if v39 {
						v41 = (v38 <= 5u32);
						v44 = v41;
						break 'b8;
					} else {
						v44 = v39;
						break 'b8;
					}
				}
				if ((!v44)) {
					v55 = false;
					break 'b3;
				} else {
					'b13: {
						v48 = a2.wrapping_add(32u32);
						v49 = v48.wrapping_add(16u32);
						v52 = (((a0.wrapping_add(((v48 as u64))) as u64)) as *const u32).read_unaligned();
						v53 = (v52 == 2u32);
						if v53 {
							v60 = (((a0.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v62 = (((v60 & 255u32)) == v24);
							v65 = v62;
							break 'b13;
						} else {
							v65 = v53;
							break 'b13;
						}
					}
					'b16: {
						v66 = (v65 as i32);
						v69 = (((a0.wrapping_add(((v49 as u64))) as u64)) as *const u32).read_unaligned();
						v70 = (v69 == 2u32);
						if v70 {
							v75 = (((a0.wrapping_add(((v49.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v77 = (((v75 & 255u32)) == v24);
							v80 = v77;
							break 'b16;
						} else {
							v80 = v70;
							break 'b16;
						}
					}
					if ((v66 == ((v80 as i32)))) {
						v55 = false;
						break 'b3;
					} else {
						'b21: {
							if v65 {
								v88 = v48;
								break 'b21;
							} else {
								v88 = v49;
								break 'b21;
							}
						}
						'b24: {
							if v65 {
								v92 = v49;
								break 'b24;
							} else {
								v92 = v48;
								break 'b24;
							}
						}
						'b27: {
							v95 = (((a0.wrapping_add(((v92 as u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 == 4u32);
							if v96 {
								v101 = v96;
								break 'b27;
							} else {
								v99 = (v95 == 5u32);
								v101 = v99;
								break 'b27;
							}
						}
						'b30: {
							if v101 {
								v106 = v101;
								break 'b30;
							} else {
								v104 = (v95 == 2u32);
								if v104 {
									v118 = (((a0.wrapping_add(((v92.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v120 = (((v118 & 255u32)) != v24);
									v106 = v120;
									break 'b30;
								} else {
									v106 = v104;
									break 'b30;
								}
							}
						}
						v110 = (((a0.wrapping_add(((v88.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v112 = (v110.wrapping_shr(16u32 as u32) & 255u32);
						if ((!v106)) {
							v55 = false;
							break 'b3;
						} else {
							v127 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v112 >= v127)) {
								v55 = false;
								break 'b3;
							} else {
								v137 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v112)))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v137 != 1u32)) {
									v55 = false;
									break 'b3;
								} else {
									v144 = (((a0.wrapping_add(((a1.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((((v144.wrapping_shr(v112 as u32) & 1u32)) != 0u32)) {
										v55 = false;
										break 'b3;
									} else {
										'b43: {
											if v65 {
												v153 = 0u32;
												break 'b43;
											} else {
												v153 = 1u32;
												break 'b43;
											}
										}
										(((a3 as u64)) as *mut u32).write_unaligned(v153);
										(((a4 as u64)) as *mut u32).write_unaligned(v112);
										v55 = true;
										break 'b3;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v55;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5afad93c8486438c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v6, v7);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b6c68b672920ba9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v0 = k;
	v9 = i07a166e3b65c3db0(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v16 = clt_r(v9, splat(v14 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(v14 as u32), v9);
	v19 = i07a166e3b65c3db0(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v20 = ic4d1f821c5fd73ea(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<1, 2>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = (((v13 as u64)) as *const u32).read_unaligned();
	v29 = clt_r(v26, splat(v27 as u32));
	v30 = bic_r(v0, v29);
	return bsl_r(v30, splat(v27 as u32), v26);
}

/// `enc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b77baf22a18927a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	'b3: {
		v1 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (fp as u64).wrapping_add(12544);
		v18 = (fp as u64).wrapping_add(24064);
		ic0e3bcb356137f72(cx, fp.wrapping_add(44032), v1, a0, a2);
		v20 = (fp as u64).wrapping_add(61440);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 248);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 248);
		v23 = v17.wrapping_add(248u64);
		core::ptr::copy((a3 as u64) as *const u8, (v23 as u64) as *mut u8, 104);
		v26 = (((v12.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v16;
			break 'b3;
		} else {
			v31 = v14;
			break 'b3;
		}
	}
	v32 = (fp as u64).wrapping_add(32256);
	v33 = v32.wrapping_add(0u64);
	v34 = v17.wrapping_add(0u64);
	core::ptr::copy((v34 as u64) as *const u8, (v33 as u64) as *mut u8, 248);
	v36 = v32.wrapping_add(248u64);
	core::ptr::copy((v23 as u64) as *const u8, (v36 as u64) as *mut u8, 104);
	(((v32.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(v31);
	return ;
}

/// `wv_match_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ba91936c30618fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v59: R<1>;
	let mut v65: bool;
	let mut v60: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	'b5: {
		v1 = k;
		v16 = i7c17683c9768e7af(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<1, 2>(v16);
		v19 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v37 = bsl_r(v28, v36, splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = add64(a1, splat64(8u64 as u64));
						v53 = lda_u64(v52, v48);
						v54 = add64(a1, splat64(40u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = i8855ca9a274a3015(cx, fp.wrapping_add(4608), v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = i34c7bb1d44245c6f(cx, fp.wrapping_add(3584), v75, a1, v17, v63);
										(v62, v63, v64) = (v75, v79, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bcbe13ffe76d669(cx: Cx) {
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
	i073734e3258fcf53(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c19411789d1fff9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) {
	let mut v0: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v41 = fla((fp as u64).wrapping_add(0), 4);
	v42 = (fp as u64).wrapping_add(0);
	v43 = a1.wrapping_sub(v42);
	v44 = add64(v41, splat64(v43 as u64));
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(v44, splat64(256u64 as u64));
	v8 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v27, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v30, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(1024), 16);
	cpyb((fp as u64).wrapping_add(1024), (fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c3ac4f0e67d6e96(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i11146b8cec273c92(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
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

/// `enc_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c4e406cec7117b2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v97: R<1>;
	let mut v125: R<1>;
	v1 = k;
	v128 = fla((fp as u64).wrapping_add(0), 4);
	v129 = (fp as u64).wrapping_add(0);
	v130 = a1.wrapping_sub(v129);
	v131 = add64(v128, splat64(v130 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(v131, splat64(640u64 as u64));
	v20 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r))));
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v65 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r))));
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r))));
			v40 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r))));
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = i22763cc3d661d2e7(cx, fp.wrapping_add(15872), v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = i22763cc3d661d2e7(cx, fp.wrapping_add(15872), v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c63704059f1730d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v23: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u32;
	let mut v95: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: bool;
	let mut v114: bool;
	let mut v119: u32;
	let mut v123: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v130: i32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v171: bool;
	let mut v151: R<2>;
	let mut v547: u64;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v548: u64;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v175: u32;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v164: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v225: u64;
	let mut v208: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v233: u32;
	let mut v210: R<1>;
	let mut v222: R<1>;
	let mut v242: u64;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v213: u32;
	let mut v215: u32;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v244: u32;
	let mut v247: u32;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v549: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v382: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v407: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v386: R<2>;
	let mut v550: u64;
	let mut v388: R<2>;
	let mut v390: u32;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v409: u32;
	let mut v410: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: u32;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v337: u64;
	let mut v338: u32;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v316: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v344: u32;
	let mut v374: u32;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v347: u32;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: u64;
	let mut v496: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v511: u32;
	let mut v513: u32;
	let mut v514: R<2>;
	let mut v531: u64;
	let mut v518: R<2>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v539: u32;
	'b5: {
		v3 = k;
		v23 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		v36 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = (fp as u64).wrapping_add(9472);
		v87 = (fp as u64).wrapping_add(10240);
		i70831b2bd170e0db(cx, fp.wrapping_add(18944), v3, a0, v35);
		v89 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 24);
		core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 24);
		v93 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v95 = ((((v87.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v96 = (fp as u64).wrapping_add(11008);
		v97 = (fp as u64).wrapping_add(11776);
		i70831b2bd170e0db(cx, fp.wrapping_add(18944), v3, a0, v51);
		core::ptr::copy((v89 as u64) as *const u8, (v97 as u64) as *mut u8, 24);
		core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 24);
		v102 = (((v97.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = v85;
				break 'b16;
			} else {
				if v72 {
					v114 = (!v95);
					v110 = v114;
					break 'b16;
				} else {
					v110 = v72;
					break 'b16;
				}
			}
		} else {
			v110 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v110 {
			v119 = v102;
			break 'b21;
		} else {
			v119 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v72 {
			v123 = a2;
			break 'b24;
		} else {
			v123 = v72;
			break 'b24;
		}
	}
	'b27: {
		if v123 {
			v125 = (!v95);
			v128 = v125;
			break 'b27;
		} else {
			v128 = v123;
			break 'b27;
		}
	}
	v130 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v131 = (v130 as u32);
	(v133, v134, v135) = (v3, a6, splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v136 = any(&v133);
			if v136 {
				v139 = clt_r(v134, splat(v106 as u32));
				v140 = and_r(v133, v139);
				v141 = any(&v140);
				if v141 {
					'b38: {
						v144 = i700248f03da51df8(cx, fp.wrapping_add(18944), v140, a0, v86, v134);
						v145 = cne_r(v144, splat(4294967295u32 as u32));
						v146 = v145;
						v147 = and_r(v140, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(14336), 4);
							v547 = (fp as u64).wrapping_add(14336);
							v152 = ifa21427fb30b92e8(cx, fp.wrapping_add(18944), v147, splat64(a0 as u64), a1, a2, v144, v547);
							v154 = bsl_r(v147, cne_r(v152, splat((0i64 as i32) as u32)), v145);
							v157 = v154;
							break 'b38;
						} else {
							v157 = v145;
							break 'b38;
						}
					}
					v158 = v157;
					v159 = bic_r(v140, v158);
					v162 = bsl_r(v140, add_r(v135, bsl_r(v159, splat(0u32 as u32), splat(1u32 as u32))), v135);
					if v141 {
						v164 = add_r(v134, splat(a7 as u32));
						(v133, v134, v135) = (v140, v164, v162);
						continue 'l28;
					} else {
						(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v162);
						break 'b33;
					}
				} else {
					(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v135);
					break 'b33;
				}
			} else {
				(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v135);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v171 = any(&v167);
				if v171 {
					v183 = clt_r(v168, splat(v119 as u32));
					v184 = and_r(v167, v183);
					v185 = any(&v184);
					if v185 {
						'b50: {
							v189 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v190 = fla((fp as u64).wrapping_add(14336), 4);
							v548 = (fp as u64).wrapping_add(14336);
							v191 = i515708fddc944213(cx, fp.wrapping_add(18944), v184, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v189, v168, v548);
							v195 = ceq_r(v191, splat((0i64 as i32) as u32));
							v196 = and_r(v184, v195);
							v197 = bic_r(v184, v196);
							v198 = any(&v197);
							if v198 {
								'b54: {
									if v85 {
										v208 = 1u32;
										break 'b54;
									} else {
										v208 = 0u32;
										break 'b54;
									}
								}
								v210 = bsl_r(v197, add_r(v169, splat(v208 as u32)), v169);
								if v128 {
									v213 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v215 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v216 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v217 = ifb48c12669307d36(cx, fp.wrapping_add(18944), v197, a0, v35, v213, v215, v216, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
									v219 = bsl_r(v197, add_r(v170, v217), v170);
									(v203, v204) = (v210, v219);
									break 'b50;
								} else {
									(v203, v204) = (v210, v170);
									break 'b50;
								}
							} else {
								(v203, v204) = (v169, v170);
								break 'b50;
							}
						}
						if v185 {
							v222 = add_r(v168, splat(a7 as u32));
							(v167, v168, v169, v170) = (v184, v222, v203, v204);
							continue 'l33;
						} else {
							(v173, v174) = (v204, v203);
							break 'b41;
						}
					} else {
						(v173, v174) = (v170, v169);
						break 'b41;
					}
				} else {
					(v173, v174) = (v170, v169);
					break 'b41;
				}
			}
			'b53: {
				v175 = i2e80277ede116d37(cx, fp.wrapping_add(18944), v3, v173, a6, a7, a8);
				v176 = i2e80277ede116d37(cx, fp.wrapping_add(18944), v3, v174, a6, a7, a8);
				v178 = ceq_r(a6, splat(0u32 as u32));
				v179 = and_r(v3, v178);
				v180 = any(&v179);
				if v180 {
					'b57: {
						v225 = a9.wrapping_add(0u64);
						if v72 {
							v237 = i30699617d0fb6e4e(cx, fp.wrapping_add(18944), v179, a3, v175);
							v240 = v237;
							break 'b57;
						} else {
							v240 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v225 as u64)) as *mut u32).write_unaligned(v240);
						v242 = a9.wrapping_add(4u64);
						if v85 {
							v244 = i30699617d0fb6e4e(cx, fp.wrapping_add(18944), v179, a5, v176);
							v247 = v244;
							break 'b66;
						} else {
							v247 = 4294967295u32;
							break 'b66;
						}
					}
					(((v242 as u64)) as *mut u32).write_unaligned(v247);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v230 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v231 = fla((fp as u64).wrapping_add(14336), 4);
				v233 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v233 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				if ((0u32 < v106)) {
					(v250, v251, v252) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v253 = add_r(splat(v250 as u32), a6);
							v254 = fla((fp as u64).wrapping_add(15872), 4);
							v549 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v257 = clt_r(v253, splat(v106 as u32));
							v258 = and_r(v3, v257);
							v259 = bic_r(v3, v257);
							v260 = any(&v258);
							if v260 {
								v268 = i700248f03da51df8(cx, fp.wrapping_add(18944), v258, a0, v86, v253);
								v271 = v268;
								break 'b71;
							} else {
								v271 = splat(v23 as u32);
								break 'b71;
							}
						}
						'b78: {
							v272 = bsl_r(v259, splat(4294967295u32 as u32), v271);
							v274 = cne_r(v272, splat(4294967295u32 as u32));
							v275 = and_r(v3, v274);
							v276 = bic_r(v3, v274);
							v277 = any(&v275);
							if v277 {
								v279 = ifa21427fb30b92e8(cx, fp.wrapping_add(18944), v275, splat64(a0 as u64), a1, a2, v272, v549);
								v282 = v279;
								break 'b78;
							} else {
								v282 = splat(v29 as u32);
								break 'b78;
							}
						}
						'b86: {
							v283 = bsl_r(v276, splat((0i64 as i32) as u32), v282);
							v284 = fla((fp as u64).wrapping_add(16640), 8);
							v285 = cne_r(v283, splat((0i64 as i32) as u32));
							v286 = v285;
							v287 = bic_r(v3, v286);
							v288 = bsl_r(v287, splat(0u32 as u32), splat(1u32 as u32));
							v289 = fla((fp as u64).wrapping_add(16896), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v288, a6, a7, a8);
							v291 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v294 = fla((fp as u64).wrapping_add(17152), 8);
							v298 = and_r(v285, ceq_r(v283, splat(v131 as u32)));
							v299 = bic_r(v3, v298);
							v300 = bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32));
							v301 = fla((fp as u64).wrapping_add(17408), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v300, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v307 = and_r(v285, splat(if ((v230 != 4294967295u32)) { u32::MAX } else { 0 }));
							v308 = and_r(v3, v307);
							v309 = any(&v308);
							if v309 {
								'b90: {
									if v309 {
										v337 = a1.wrapping_add(32u64);
										v338 = (((v337 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v338)) {
											v316 = 0u32;
											'l95: loop {
												v317 = add_r(splat(v230 as u32), v251);
												v318 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v319 = add_r(v317, v318);
												v320 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
												v321 = i71f9f898b0451e24(cx, fp.wrapping_add(18944), v308, a0, v320, v272, splat(v316 as u32));
												i5226601468a40f67(cx, fp.wrapping_add(18944), v308, a3, v319, splat(v316 as u32), v321);
												if v309 {
													v344 = v316.wrapping_add(1u32);
													if v309 {
														v347 = (((v337 as u64)) as *const u32).read_unaligned();
														if ((v344 < v347)) {
															v316 = v344;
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
								v324 = add_r(splat(v230 as u32), v251);
								v325 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v326 = add_r(v324, v325);
								v328 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v329 = mul_r(splat(4u32 as u32), v326);
								{ let i = words1(v329); stj_u32(v308, v283, |j| ((0u64.wrapping_add((v328 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i236411079aeac155(cx, fp.wrapping_add(20480), v308, a3, v326, v283);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v313 = and_r(v3, v298);
							v314 = any(&v313);
							if v314 {
								v353 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v354 = add_r(v252, v353);
								v355 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v357 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v358 = i71f9f898b0451e24(cx, fp.wrapping_add(18944), v313, a0, v355, v272, splat(v357 as u32));
								v360 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v354));
								{ let i = words1(v360); stj_u64(v313, v358, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v366 = fla((fp as u64).wrapping_add(16644), 8);
						v367 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v368 = add_r(v251, v367);
						v369 = fla((fp as u64).wrapping_add(17156), 8);
						v370 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v371 = add_r(v252, v370);
						v372 = any(&v3);
						if v372 {
							v374 = v250.wrapping_add(a7);
							if v372 {
								if ((v374 < v106)) {
									(v250, v251, v252) = (v374, v368, v371);
									continue 'l64;
								} else {
									(v262, v263) = (v368, v371);
									break 'b65;
								}
							} else {
								(v262, v263) = (v368, v371);
								break 'b65;
							}
						} else {
							(v262, v263) = (v368, v371);
							break 'b65;
						}
					}
				} else {
					(v262, v263) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v119)) {
					(v382, v383, v384, v385) = (0u32, splat(0u32 as u32), v262, v263);
					'l72: loop {
						'b79: {
							v386 = fla((fp as u64).wrapping_add(15616), 4);
							v550 = (fp as u64).wrapping_add(15616);
							{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							v388 = fla((fp as u64).wrapping_add(15872), 4);
							v390 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v392 = i515708fddc944213(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v390, add_r(splat(v382 as u32), a6), v550);
							{ let v = v392; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
							v395 = ceq_r(v394, splat((1i64 as i32) as u32));
							v397 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v398 = (v397 != 0u32);
							v399 = and_r(v395, splat(1));
							v402 = cne_r(v399, splat(((v398 as i32)) as u32));
							v403 = bic_r(v3, v402);
							v405 = bsl_r(v403, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v128 {
								v414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v415 = cne_r(v414, splat((0i64 as i32) as u32));
								v418 = v415;
								break 'b79;
							} else {
								v418 = splat(if v128 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v419 = v418;
							v420 = and_r(v3, v419);
							v421 = bic_r(v3, v419);
							v422 = any(&v420);
							if v422 {
								v425 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v427 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v428 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								v430 = ifb48c12669307d36(cx, fp.wrapping_add(18944), v420, a0, v35, v425, v427, v428, v405, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
								v433 = v430;
								break 'b87;
							} else {
								v433 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v435 = bsl_r(v421, splat(0u32 as u32), v433);
							v436 = fla((fp as u64).wrapping_add(16640), 8);
							if v85 {
								v438 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v439 = cne_r(v438, splat((0i64 as i32) as u32));
								v442 = v439;
								break 'b97;
							} else {
								v442 = splat(if v85 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v443 = v442;
							v444 = bic_r(v3, v443);
							v445 = bsl_r(v444, splat(0u32 as u32), splat(1u32 as u32));
							v446 = fla((fp as u64).wrapping_add(16896), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v445, a6, a7, a8);
							v448 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v451 = fla((fp as u64).wrapping_add(17152), 8);
							v452 = v435;
							v453 = fla((fp as u64).wrapping_add(17408), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v452, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v457 = fla((fp as u64).wrapping_add(17664), 8);
							v458 = v405;
							v461 = ceq_r(v458, splat(v131 as u32));
							v462 = bic_r(v3, v461);
							v463 = bsl_r(v462, splat(0u32 as u32), v452);
							v464 = fla((fp as u64).wrapping_add(17920), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(18944), v3, v463, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(17920), &v3, 8);
							if v85 {
								v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v470 = cne_r(v469, splat((0i64 as i32) as u32));
								v473 = v470;
								break 'b108;
							} else {
								v473 = splat(if v85 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v474 = v473;
							v475 = and_r(v3, v474);
							v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
							v479 = and_r(v473, cne_r(v476, splat(4294967295u32 as u32)));
							v480 = and_r(v3, v479);
							v481 = any(&v480);
							if v481 {
								v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
								v484 = add_r(v483, v383);
								v485 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v486 = add_r(v484, v485);
								v487 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
								i5226601468a40f67(cx, fp.wrapping_add(18944), v480, a5, v486, splat(0u32 as u32), v487);
								v489 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(8 * r))));
								v490 = add_r(v489, v383);
								v491 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v492 = add_r(v490, v491);
								v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(8 * r))));
								v495 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v496 = mul_r(splat(4u32 as u32), v492);
								{ let i = words1(v496); stj_u32(v480, v493, |j| ((0u64.wrapping_add((v495 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i236411079aeac155(cx, fp.wrapping_add(20480), v480, a5, v492, v493);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v506 = cne_r(v452, splat(0u32 as u32));
							v507 = and_r(v3, v506);
							v508 = any(&v507);
							if v508 {
								'b121: {
									v511 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v513 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v514 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									if ((v230 != 4294967295u32)) {
										v531 = a3;
										break 'b121;
									} else {
										v531 = 0u64;
										break 'b121;
									}
								}
								v532 = add_r(splat(v230 as u32), v384);
								v533 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v534 = add_r(v532, v533);
								v535 = ld_u32(((fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
								v537 = ifb48c12669307d36(cx, fp.wrapping_add(18944), v507, a0, v35, v511, v513, v514, v458, v531, v534, a4, add_r(v385, v535), v131);
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v518 = fla((fp as u64).wrapping_add(16644), 8);
						v519 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v520 = add_r(v383, v519);
						v521 = fla((fp as u64).wrapping_add(17156), 8);
						v522 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v523 = add_r(v384, v522);
						v524 = fla((fp as u64).wrapping_add(17668), 8);
						v525 = ld_u32(((fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
						v526 = add_r(v385, v525);
						v527 = any(&v3);
						if v527 {
							v539 = v382.wrapping_add(a7);
							if v527 {
								if ((v539 < v119)) {
									(v382, v383, v384, v385) = (v539, v520, v523, v526);
									continue 'l72;
								} else {
									v407 = v526;
									break 'b73;
								}
							} else {
								v407 = v526;
								break 'b73;
							}
						} else {
							v407 = v526;
							break 'b73;
						}
					}
				} else {
					v407 = v263;
					break 'b73;
				}
			}
			v409 = (words1(v407)[first(&v3) & 7] as u32);
			v410 = i18b8f4704b42840a(cx, fp.wrapping_add(18944), v3, a4, v409, a6, a7, a8);
			return ;
		}
	}
}

/// `tr_spec`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c744c1df432eff1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: bool;
	let mut v37: u32;
	let mut v50: bool;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v62: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v113: u32;
	let mut v92: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v130: bool;
	let mut v146: u32;
	let mut v436: u32;
	let mut v446: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v457: u32;
	let mut v153: u32;
	let mut v225: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v467: u32;
	let mut v475: u32;
	let mut v206: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v173: u32;
	let mut v236: u32;
	let mut v171: u32;
	let mut v237: u32;
	let mut v179: u32;
	let mut v189: u32;
	let mut v246: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v247: bool;
	let mut v244: u32;
	let mut v275: bool;
	let mut v273: bool;
	let mut v255: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v309: bool;
	let mut v307: bool;
	let mut v264: u32;
	let mut v313: bool;
	let mut v316: bool;
	let mut v268: u8;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: bool;
	let mut v285: u32;
	let mut v298: u32;
	let mut v288: bool;
	let mut v300: u32;
	let mut v303: u32;
	let mut v305: bool;
	let mut v291: bool;
	let mut v294: bool;
	let mut v323: u32;
	let mut v325: bool;
	let mut v328: bool;
	let mut v384: bool;
	let mut v392: u32;
	let mut v400: u32;
	let mut v342: bool;
	let mut v340: bool;
	let mut v345: bool;
	let mut v348: bool;
	let mut v410: u32;
	let mut v419: u32;
	let mut v365: u32;
	let mut v413: u64;
	let mut v414: u32;
	let mut v330: u32;
	let mut v368: bool;
	let mut v426: u32;
	let mut v335: u8;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v372: bool;
	let mut v375: bool;
	let mut v352: u32;
	let mut v355: bool;
	let mut v358: bool;
	let mut v361: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v24 = false;
	v27 = 0u32;
	'l1: loop {
		'b6: {
			v28 = (v27 as u64);
			v29 = a3.wrapping_add(v28);
			v31 = (((a0.wrapping_add(v28) as u64)) as *const u32).read_unaligned();
			(((v29 as u64)) as *mut u32).write_unaligned(v31);
			v33 = any(&v6);
			if v33 {
				v37 = v27.wrapping_add(4u32);
				if v33 {
					if ((v37 < 128u32)) {
						v27 = v37;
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
		'b11: {
			if ((a2 == 0u32)) {
				v50 = true;
				break 'b11;
			} else {
				'b15: {
					v47 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v47)) {
						(v52, v53) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v55 = 64u32.wrapping_add(v52.wrapping_mul(16u32));
								v58 = (((a0.wrapping_add(((v55 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v58 & 1u32)) != 0u32)) {
									v66 = v53;
									break 'b20;
								} else {
									v70 = 0u32;
									'l21: loop {
										'b33: {
											v75 = a3.wrapping_add(((64u32.wrapping_add(v53.wrapping_mul(16u32)).wrapping_add(v70) as u64)));
											v79 = (((a0.wrapping_add(((v55.wrapping_add(v70) as u64))) as u64)) as *const u32).read_unaligned();
											(((v75 as u64)) as *mut u32).write_unaligned(v79);
											if v33 {
												v84 = v70.wrapping_add(4u32);
												if v33 {
													if ((v84 < 16u32)) {
														v70 = v84;
														continue 'l21;
													} else {
														break 'b33;
													}
												} else {
													break 'b33;
												}
											} else {
												break 'b33;
											}
										}
										v82 = v53.wrapping_add(1u32);
										v66 = v82;
										break 'b20;
									}
								}
							}
							if v33 {
								v92 = v52.wrapping_add(1u32);
								if v33 {
									if ((v92 < v47)) {
										(v52, v53) = (v92, v66);
										continue 'l14;
									} else {
										v62 = v66;
										break 'b15;
									}
								} else {
									v62 = v66;
									break 'b15;
								}
							} else {
								v62 = v66;
								break 'b15;
							}
						}
					} else {
						v62 = 0u32;
						break 'b15;
					}
				}
				if v33 {
					'b28: {
						v101 = (((a1.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v103 = (((a1.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
						v105 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v107 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v107 != 0u32)) {
							v113 = 1u32;
							break 'b28;
						} else {
							v113 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v33 {
							(v115, v116, v117) = (16u32, v62, true);
							'l40: loop {
								'b47: {
									if v33 {
										(v124, v125, v126, v127, v128, v129) = (v6, v12, 0u32, 0u32, v116, v117);
										'l46: loop {
											'b59: {
												v130 = any(&v124);
												if v130 {
													if ((0u32 < v103)) {
														(v137, v138) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v140 = v101.wrapping_add(8u32.wrapping_mul(v137));
																v143 = (((a1.wrapping_add(((v140 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v143 != a2)) {
																	v153 = v138;
																	break 'b77;
																} else {
																	if v130 {
																		'b101: {
																			v160 = (((a1.wrapping_add(((v140.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v161 = v160.wrapping_shr(8u32 as u32);
																			v162 = v161.wrapping_shr(8u32 as u32);
																			if v130 {
																				(v167, v168) = (0u32, 0u32);
																				'l100: loop {
																					v171 = v168.wrapping_add(((v162.wrapping_shr(v167 as u32) & 1u32)));
																					if v130 {
																						v179 = v167.wrapping_add(1u32);
																						if v130 {
																							if ((v179 < 32u32)) {
																								(v167, v168) = (v179, v171);
																								continue 'l100;
																							} else {
																								v173 = v171;
																								break 'b101;
																							}
																						} else {
																							v173 = v171;
																							break 'b101;
																						}
																					} else {
																						v173 = v171;
																						break 'b101;
																					}
																				}
																			} else {
																				v173 = 0u32;
																				break 'b101;
																			}
																		}
																		'b117: {
																			if ((((v161 & 255u32)) != 0u32)) {
																				v189 = 1u32;
																				break 'b117;
																			} else {
																				v189 = 0u32;
																				break 'b117;
																			}
																		}
																		if ((v173.wrapping_add(v189) == v115)) {
																			'b135: {
																				if ((v126 == 0u32)) {
																					break 'b135;
																				} else {
																					if ((v161 > v127)) {
																						break 'b135;
																					} else {
																						v153 = v138;
																						break 'b77;
																					}
																				}
																			}
																			if ((v138 == 4294967295u32)) {
																				v153 = v161;
																				break 'b77;
																			} else {
																				if ((v161 < v138)) {
																					v153 = v161;
																					break 'b77;
																				} else {
																					v153 = v138;
																					break 'b77;
																				}
																			}
																		} else {
																			v153 = v138;
																			break 'b77;
																		}
																	} else {
																		v153 = v138;
																		break 'b77;
																	}
																}
															}
															if v130 {
																v206 = v137.wrapping_add(1u32);
																if v130 {
																	if ((v206 < v103)) {
																		(v137, v138) = (v206, v153);
																		continue 'l63;
																	} else {
																		v146 = v153;
																		break 'b59;
																	}
																} else {
																	v146 = v153;
																	break 'b59;
																}
															} else {
																v146 = v153;
																break 'b59;
															}
														}
													} else {
														v146 = 4294967295u32;
														break 'b59;
													}
												} else {
													v146 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v130 {
													if ((v146 == 4294967295u32)) {
														v225 = orr_r(v125, v124);
														(v217, v218, v219, v220, v221) = (v225, v126, v127, v128, v129);
														break 'b74;
													} else {
														if v130 {
															'b102: {
																v228 = if any(&v124) { 1u32 } else { v126 };
																v229 = if any(&v124) { v146 } else { v127 };
																if ((((v146 & 255u32)) != 0u32)) {
																	v236 = 1u32;
																	break 'b102;
																} else {
																	v236 = 0u32;
																	break 'b102;
																}
															}
															'b120: {
																v237 = v113.wrapping_add(v236);
																if v130 {
																	if ((0u32.wrapping_add(v113) < v105)) {
																		(v239, v240) = (0u32, v237);
																		'l125: loop {
																			v244 = v240.wrapping_add(((v146.wrapping_shr(8u32.wrapping_add(v239) as u32) & 1u32)));
																			if v130 {
																				v255 = v239.wrapping_add(1u32);
																				if v130 {
																					if ((v255.wrapping_add(v113) < v105)) {
																						(v239, v240) = (v255, v244);
																						continue 'l125;
																					} else {
																						v246 = v244;
																						break 'b120;
																					}
																				} else {
																					v246 = v244;
																					break 'b120;
																				}
																			} else {
																				v246 = v244;
																				break 'b120;
																			}
																		}
																	} else {
																		v246 = v237;
																		break 'b120;
																	}
																} else {
																	v246 = v237;
																	break 'b120;
																}
															}
															'b134: {
																v247 = (v246 <= v105);
																if v130 {
																	'b140: {
																		v275 = (0u32 < v246);
																		if v275 {
																			v278 = if any(&v124) { v247 } else { v275 };
																			v281 = v278;
																			break 'b140;
																		} else {
																			v281 = v275;
																			break 'b140;
																		}
																	}
																	if v281 {
																		v264 = 0u32;
																		'l154: loop {
																			v268 = (((a3.wrapping_add(((48u32.wrapping_add(v264) as u64))) as u64)) as *const u8).read_unaligned();
																			v269 = (v268 as u32);
																			v270 = i826d0b81e65cd030(cx, fp.wrapping_add(6144), v124, v146, v264, v113, v105);
																			v271 = (v269 == v270);
																			if v130 {
																				v285 = v264.wrapping_add(1u32);
																				if v130 {
																					'b176: {
																						v288 = (v285 < v246);
																						if v288 {
																							v291 = if any(&v124) { v271 } else { v288 };
																							v294 = v291;
																							break 'b176;
																						} else {
																							v294 = v288;
																							break 'b176;
																						}
																					}
																					if v294 {
																						v264 = v285;
																						continue 'l154;
																					} else {
																						v273 = v271;
																						break 'b134;
																					}
																				} else {
																					v273 = v271;
																					break 'b134;
																				}
																			} else {
																				v273 = v271;
																				break 'b134;
																			}
																		}
																	} else {
																		v273 = v247;
																		break 'b134;
																	}
																} else {
																	v273 = v247;
																	break 'b134;
																}
															}
															'b151: {
																if v130 {
																	'b155: {
																		v309 = (0u32 < v128);
																		if v309 {
																			v313 = if any(&v124) { ((!v273)) } else { v309 };
																			v316 = v313;
																			break 'b155;
																		} else {
																			v316 = v309;
																			break 'b155;
																		}
																	}
																	if v316 {
																		v298 = 0u32;
																		'l166: loop {
																			'b177: {
																				v300 = 64u32.wrapping_add(v298.wrapping_mul(16u32));
																				v303 = (((a3.wrapping_add(((v300 as u64))) as u64)) as *const u32).read_unaligned();
																				v305 = (((v303 & 1u32)) != 0u32);
																				if v305 {
																					v323 = (((a3.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v325 = if any(&v124) { ((v323 >= v246)) } else { v305 };
																					v328 = v325;
																					break 'b177;
																				} else {
																					v328 = v305;
																					break 'b177;
																				}
																			}
																			'b188: {
																				if v130 {
																					'b192: {
																						v342 = (0u32 < v246);
																						if v342 {
																							v345 = if any(&v124) { v328 } else { v342 };
																							v348 = v345;
																							break 'b192;
																						} else {
																							v348 = v342;
																							break 'b192;
																						}
																					}
																					if v348 {
																						v330 = 0u32;
																						'l202: loop {
																							v335 = (((a3.wrapping_add(((v300.wrapping_add(8u32).wrapping_add(v330) as u64))) as u64)) as *const u8).read_unaligned();
																							v336 = (v335 as u32);
																							v337 = i826d0b81e65cd030(cx, fp.wrapping_add(6144), v124, v146, v330, v113, v105);
																							v338 = (v336 == v337);
																							if v130 {
																								v352 = v330.wrapping_add(1u32);
																								if v130 {
																									'b218: {
																										v355 = (v352 < v246);
																										if v355 {
																											v358 = if any(&v124) { v338 } else { v355 };
																											v361 = v358;
																											break 'b218;
																										} else {
																											v361 = v355;
																											break 'b218;
																										}
																									}
																									if v361 {
																										v330 = v352;
																										continue 'l202;
																									} else {
																										v340 = v338;
																										break 'b188;
																									}
																								} else {
																									v340 = v338;
																									break 'b188;
																								}
																							} else {
																								v340 = v338;
																								break 'b188;
																							}
																						}
																					} else {
																						v340 = v328;
																						break 'b188;
																					}
																				} else {
																					v340 = v328;
																					break 'b188;
																				}
																			}
																			if v130 {
																				v365 = v298.wrapping_add(1u32);
																				if v130 {
																					'b209: {
																						v368 = (v365 < v128);
																						if v368 {
																							v372 = if any(&v124) { ((!v340)) } else { v368 };
																							v375 = v372;
																							break 'b209;
																						} else {
																							v375 = v368;
																							break 'b209;
																						}
																					}
																					if v375 {
																						v298 = v365;
																						continue 'l166;
																					} else {
																						v307 = v340;
																						break 'b151;
																					}
																				} else {
																					v307 = v340;
																					break 'b151;
																				}
																			} else {
																				v307 = v340;
																				break 'b151;
																			}
																		}
																	} else {
																		v307 = v273;
																		break 'b151;
																	}
																} else {
																	v307 = v273;
																	break 'b151;
																}
															}
															if v307 {
																(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																break 'b74;
															} else {
																if v130 {
																	'b173: {
																		if ((v128 == 4u32)) {
																			break 'b173;
																		} else {
																			if ((v246 > 8u32)) {
																				break 'b173;
																			} else {
																				if v130 {
																					'b191: {
																						v392 = 64u32.wrapping_add(v128.wrapping_mul(16u32));
																						(((a3.wrapping_add(((v392 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																						(((a3.wrapping_add(((v392.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v246);
																						v400 = v392.wrapping_add(8u32);
																						(((a3.wrapping_add(((v400 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						(((a3.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						if v130 {
																							if ((0u32 < v246)) {
																								v410 = 0u32;
																								'l195: loop {
																									v413 = a3.wrapping_add(((v400.wrapping_add(v410) as u64)));
																									v414 = i826d0b81e65cd030(cx, fp.wrapping_add(6144), v124, v146, v410, v113, v105);
																									(((v413 as u64)) as *mut u8).write_unaligned(((v414 as u8)));
																									if v130 {
																										v426 = v410.wrapping_add(1u32);
																										if v130 {
																											if ((v426 < v246)) {
																												v410 = v426;
																												continue 'l195;
																											} else {
																												break 'b191;
																											}
																										} else {
																											break 'b191;
																										}
																									} else {
																										break 'b191;
																									}
																								}
																							} else {
																								break 'b191;
																							}
																						} else {
																							break 'b191;
																						}
																					}
																					v419 = if any(&v124) { v128.wrapping_add(1u32) } else { v128 };
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v419, v129);
																					break 'b74;
																				} else {
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																					break 'b74;
																				}
																			}
																		}
																	}
																	v384 = if any(&v124) { false } else { v129 };
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v384);
																	break 'b74;
																} else {
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																	break 'b74;
																}
															}
														} else {
															(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
															break 'b74;
														}
													}
												} else {
													(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
													break 'b74;
												}
											}
											v222 = bic_r(v124, v217);
											v223 = any(&v222);
											if v223 {
												(v124, v125, v126, v127, v128, v129) = (v222, v217, v218, v219, v220, v221);
												continue 'l46;
											} else {
												(v132, v133) = (v220, v221);
												break 'b47;
											}
										}
									} else {
										(v132, v133) = (v116, v117);
										break 'b47;
									}
								}
								if v33 {
									v436 = v115.wrapping_sub(1u32);
									if v33 {
										if ((v436 >= 1u32)) {
											(v115, v116, v117) = (v436, v132, v133);
											continue 'l40;
										} else {
											(v119, v120) = (v132, v133);
											break 'b41;
										}
									} else {
										(v119, v120) = (v132, v133);
										break 'b41;
									}
								} else {
									(v119, v120) = (v132, v133);
									break 'b41;
								}
							}
						} else {
							(v119, v120) = (v62, true);
							break 'b41;
						}
					}
					if v33 {
						'b56: {
							if v33 {
								if ((v119 < 4u32)) {
									v446 = v119;
									'l62: loop {
										'b76: {
											if v33 {
												v457 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v446.wrapping_mul(16u32)).wrapping_add(v457) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v33 {
														v467 = v457.wrapping_add(4u32);
														if v33 {
															if ((v467 < 16u32)) {
																v457 = v467;
																continue 'l75;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
											} else {
												break 'b76;
											}
										}
										if v33 {
											v475 = v446.wrapping_add(1u32);
											if v33 {
												if ((v475 < 4u32)) {
													v446 = v475;
													continue 'l62;
												} else {
													break 'b56;
												}
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									}
								} else {
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v119);
						v50 = v120;
						break 'b11;
					} else {
						v50 = v24;
						break 'b11;
					}
				} else {
					v50 = v24;
					break 'b11;
				}
			}
		}
		return v50;
	}
}

