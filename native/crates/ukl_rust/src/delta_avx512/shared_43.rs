//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94594d00166cdb52(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v107: u32;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(15));
	v11 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-4)) }]);
	v12 = a2.checked_div(16u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v17 = icfa8642810c90c21(cx, fp.wrapping_add(6144), v1, a0, v10);
		v18 = { let (mut _a, mut _ka) = ([0u32; 16], [0u32; 16]); vst1q_u32(_a.as_mut_ptr(), v17.0[0]); vst1q_u32(_ka.as_mut_ptr(), v1.0[0]); splat(if _ka[15] != 0 { _a[15] } else { 0 }) };
		{ let v = v18; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v20 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v17, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(1796), 8);
		v24 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
		stj_u32(v1, v24, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((fp as u64).wrapping_add(2048), 4);
			v30 = icfa8642810c90c21(cx, fp.wrapping_add(4608), v1, a0, v10);
			{ let v = v30; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v33 = ceq_r(v10, splat(15u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v40 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v40, v11, v34); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 16u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v10.0[r], v49.0[r]) }]);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = icfa8642810c90c21(cx, fp.wrapping_add(4608), v1, v55, v10);
				v57 = fla((fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words1(v58); let l = words1(and_r(v11, splat(15u32 as u32))); let b = bits(&v1); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
				v61 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v65 = fla((fp as u64).wrapping_add(1796), 8);
				v66 = { let (mut _a, mut _ka) = ([0u32; 16], [0u32; 16]); vst1q_u32(_a.as_mut_ptr(), v56.0[0]); vst1q_u32(_ka.as_mut_ptr(), v1.0[0]); splat(if _ka[15] != 0 { _a[15] } else { 0 }) };
				stj_u32(v1, v66, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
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
				v82 = fla((fp as u64).wrapping_add(1792), 8);
				v86 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v11.0[r], v1.0[r]) }]);
				v87 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v91 = fla((fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v95 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v75 = fla((fp as u64).wrapping_add(1792), 8);
		v76 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9463f2de3039ff4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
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
					v37 = if4cfc0659003549f(cx, fp.wrapping_add(2048), v26, a0, a1);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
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
					i0cfe1e9aac4ba86c(cx, fp.wrapping_add(2048), v50, a0);
					v54 = if4cfc0659003549f(cx, fp.wrapping_add(2048), v50, a0, a1);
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

/// `po_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i946c486fd7ad600e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: i64;
	let mut v25: i64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: i64;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v38: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v90: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v48: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v96: u64;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v85: u32;
	let mut v116: R<1>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v128: bool;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v157: u32;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v21 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v27 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v21 != 0u32)) {
			v31 = ((-1i64 as i32) as i64);
			v32 = i8c2851dbf90fa5b0(cx, fp.wrapping_add(13312), v4, a0, v23, v25, v31, v31);
			(v40, v41, v42, v43) = (v4, 0u32, splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v44 = any(&v40);
					if v44 {
						v51 = clt_r(splat(v41 as u32), v32);
						v52 = and_r(v40, v51);
						v53 = any(&v52);
						if v53 {
							'b20: {
								v57 = i6e4645e34a8b8f8a(cx, fp.wrapping_add(13312), v52, a0, v23, v25, v31, v31, ((v41 as i64)));
								v58 = cne_r(v57, splat(4294967295u32 as u32));
								v59 = v58;
								v60 = and_r(v52, v59);
								v61 = any(&v60);
								if v61 {
									v64 = cat_w(v57, R([vdupq_n_u32(0); 1]));
									v65 = fla((fp as u64).wrapping_add(12288), 8);
									v66 = idbf3afb7decb4faf(cx, fp.wrapping_add(13312), v60, splat64(a0 as u64), splat64(v23 as u64), v64, v65);
									v68 = bsl_r(v60, ceq_r(v66, splat(1u32 as u32)), v58);
									v71 = v68;
									break 'b20;
								} else {
									v71 = v58;
									break 'b20;
								}
							}
							v72 = v71;
							v73 = and_r(v52, v72);
							v74 = fla((fp as u64).wrapping_add(12288), 8);
							v75 = ld64n((fp as u64).wrapping_add(12288) as u64);
							v78 = and_r(v71, eq64(v75, a2));
							v79 = and_r(v52, v78);
							v80 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), v42);
							v81 = orr_r(v43, v79);
							v82 = bic_r(v52, v81);
							v83 = any(&v82);
							if v83 {
								v85 = v41.wrapping_add(1u32);
								(v40, v41, v42, v43) = (v82, v85, v80, v81);
								continue 'l3;
							} else {
								(v46, v47) = (v81, v80);
								break 'b11;
							}
						} else {
							(v46, v47) = (v43, v42);
							break 'b11;
						}
					} else {
						(v46, v47) = (v43, v42);
						break 'b11;
					}
				}
				v48 = bic_r(v4, v46);
				(v35, v36, v37) = (v48, v46, v47);
				break 'b4;
			}
		} else {
			(v35, v36, v37) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b14: {
		v38 = any(&v35);
		if v38 {
			'b19: {
				if v38 {
					if ((0u32 < v27)) {
						(v92, v93, v94, v95) = (v35, 0u32, v36, v37);
						'l21: loop {
							'b27: {
								v96 = (v93 as u64);
								v100 = eq64(and_r(shr64(a3, (v96 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v101 = and_r(v92, v100);
								v102 = bic_r(v92, v101);
								v103 = bic_r(v102, v94);
								v104 = any(&v103);
								if v104 {
									v116 = i919c847646d62927(cx, fp.wrapping_add(13312), v103, a0, a1, v93);
									(v124, v125, v126, v127) = (v103, 0u32, v95, v94);
									'l26: loop {
										v128 = any(&v124);
										if v128 {
											v131 = clt_r(splat(v125 as u32), v116);
											v132 = and_r(v124, v131);
											v133 = any(&v132);
											if v133 {
												v136 = fla((fp as u64).wrapping_add(12288), 8);
												v137 = a1.wrapping_add(72u64);
												v138 = ia7f7f3ff576571a6(cx, fp.wrapping_add(25600), v132, a0, v28, v137, v93);
												v139 = i8d6bb0f22ee2672e(cx, fp.wrapping_add(25600), v132, splat64(a0 as u64), splat64(v28 as u64), splat64(v137 as u64), v138, splat(v125 as u32), v136);
												v140 = ceq_r(v139, splat(1u32 as u32));
												v141 = v140;
												v142 = and_r(v132, v141);
												v143 = ld64n((fp as u64).wrapping_add(12288) as u64);
												v146 = and_r(v140, eq64(v143, a2));
												v147 = and_r(v132, v146);
												v148 = bsl_r(v147, splat(if true { u32::MAX } else { 0 }), v126);
												v149 = orr_r(v127, v147);
												v150 = bic_r(v132, v149);
												v151 = any(&v150);
												if v151 {
													v154 = v125.wrapping_add(1u32);
													(v124, v125, v126, v127) = (v150, v154, v148, v149);
													continue 'l26;
												} else {
													(v119, v120) = (v149, v148);
													break 'b27;
												}
											} else {
												(v119, v120) = (v127, v126);
												break 'b27;
											}
										} else {
											(v119, v120) = (v127, v126);
											break 'b27;
										}
									}
								} else {
									(v119, v120) = (v94, v95);
									break 'b27;
								}
							}
							v121 = bic_r(v92, v119);
							v122 = any(&v121);
							if v122 {
								v157 = v93.wrapping_add(1u32);
								if v122 {
									if ((v157 < v27)) {
										(v92, v93, v94, v95) = (v121, v157, v119, v120);
										continue 'l21;
									} else {
										(v106, v107) = (v119, v120);
										break 'b19;
									}
								} else {
									(v106, v107) = (v119, v120);
									break 'b19;
								}
							} else {
								(v106, v107) = (v119, v120);
								break 'b19;
							}
						}
					} else {
						(v106, v107) = (v36, v37);
						break 'b19;
					}
				} else {
					(v106, v107) = (v36, v37);
					break 'b19;
				}
			}
			v108 = bic_r(v35, v106);
			v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v107);
			v90 = v109;
			break 'b14;
		} else {
			v90 = v37;
			break 'b14;
		}
	}
	return v90;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i947b0cd5c21ad050(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(83968), v6);
	v57 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = if762121b01fc084b(cx, fp.wrapping_add(83968), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id2ad57e00e046617(cx, fp.wrapping_add(83968), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = fla((fp as u64).wrapping_add(26880), 216);
					ic62394c816c78b7c(cx, fp.wrapping_add(83968), v103, v54, v68, v71, true);
					v109 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v103, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v103, 216);
					v113 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v114 = fla((fp as u64).wrapping_add(33792), 64);
					v115 = v68.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = icf4e1a1928d3c175(cx, fp.wrapping_add(83968), v103, v54, v116);
					v118 = fla((fp as u64).wrapping_add(35840), 64);
					id097e43695e3481e(cx, fp.wrapping_add(83968), v103, v117, v113);
					v120 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v103, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v103, 64);
					v124 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v125 = (((v115 as u64)) as *const u32).read_unaligned();
					v126 = icf4e1a1928d3c175(cx, fp.wrapping_add(83968), v103, v54, v125);
					v127 = fla((fp as u64).wrapping_add(38144), 104);
					v129 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = icf4e1a1928d3c175(cx, fp.wrapping_add(83968), v103, v54, v129);
					v131 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v103, 64);
					v133 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v135 = lda_u32_o(add64(v133, splat64(4u64 as u64)), v103);
					v136 = fla((fp as u64).wrapping_add(41472), 104);
					ie0dc3d64bfa40e19(cx, fp.wrapping_add(83968), v103, splat64(v130 as u64), v106, v135);
					v138 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v103, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v103, 104);
					v142 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v144 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v145 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v103, 216);
					v147 = fla((fp as u64).wrapping_add(84152), 216);
					v148 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v150 = lda_u32_o(add64(v148, splat64(0u64 as u64)), v103);
					v153 = clt_r(v94, add_r(v150, splat(8u32 as u32)));
					v154 = and_r(v103, v153);
					v155 = any(&v154);
					if v155 {
						v158 = fla((fp as u64).wrapping_add(44800), 288);
						i6b5f5b6bccc7151a(cx, fp.wrapping_add(83968), v154, v106, splat64(v126 as u64));
						v160 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v154, 288);
						icb74c3b3927d816e(cx, fp.wrapping_add(83968), v154, splat64(v126 as u64), v127, v158, v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v165 = fla((fp as u64).wrapping_add(54016), 216);
				i736addff963a34b2(cx, fp.wrapping_add(83968), v103, v106);
				v167 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v103, 216);
				v169 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v170 = fla((fp as u64).wrapping_add(60928), 216);
				i736addff963a34b2(cx, fp.wrapping_add(83968), v103, v106);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v103, 216);
				v174 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v175 = add_r(v169, v174);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v103, 64);
				v177 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v179 = lda_u32_o(add64(v177, splat64(4u64 as u64)), v103);
				v182 = clt_r(v94, mul_r(v175, v179));
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = fla((fp as u64).wrapping_add(67840), 480);
					i3bf7897fcf63794d(cx, fp.wrapping_add(83968), v183, v106, splat64(v126 as u64));
					v188 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v183, 480);
					v191 = lda_u32_o(add64(v124, splat64(36u64 as u64)), v183);
					v193 = cne_r(v191, splat(0u32 as u32));
					v194 = bic_r(v183, v193);
					i9bc97325b03ab242(cx, fp.wrapping_add(83968), v183, splat64(v126 as u64), v127, v186, bsl_r(v194, v142, v144), v94);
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

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94a509c4a94773f1(cx: Cx) {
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
	iadce7464de0e49fd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94b7f0921b6a54db(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v64 = fla((fp as u64).wrapping_add(0), 4);
		v65 = (fp as u64).wrapping_add(0);
		v66 = a5.wrapping_sub(v65);
		v67 = add64(v64, splat64(v66 as u64));
		if a3 {
			v12 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v16 = v12;
			break 'b3;
		} else {
			v14 = lda_u32(a1, v1);
			v16 = v14;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v18 = lda_u32(a1, v1);
			v23 = v18;
			break 'b6;
		} else {
			v21 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v23 = v21;
			break 'b6;
		}
	}
	'b9: {
		v24 = i0b7a783829ef1d29(cx, fp.wrapping_add(8192), v1, a0, v16, a4);
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i0b7a783829ef1d29(cx, fp.wrapping_add(8192), v27, a0, v23, a4);
			v31 = bsl_r(v27, v30, v25);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v25;
			break 'b9;
		}
	}
	'b14: {
		v35 = v34;
		v36 = and_r(v1, v35);
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b15: {
				v40 = i7cae2714e7bca420(cx, fp.wrapping_add(8192), v37, a0, v16, a4, splat(a2 as u32));
				{ let v: R<2> = v40; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v37, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v37, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				v42 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
				v43 = (words1(v23)[first(&v37) & 15] as u32);
				v44 = i2c47e2739a8504c8(cx, fp.wrapping_add(15360), v37, a0, v43, a2, v42);
				v46 = ceq_r(cne_r(v44, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
				v47 = v46;
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v54 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v66 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					v55 = (words1(v16)[first(&v48) & 15] as u32);
					v56 = i2c47e2739a8504c8(cx, fp.wrapping_add(8192), v48, a0, v55, a2, v54);
					v58 = bsl_r(v48, ceq_r(v56, a4), v46);
					v61 = v58;
					break 'b15;
				} else {
					v61 = v46;
					break 'b15;
				}
			}
			v62 = bsl_r(v37, v61, splat(if false { u32::MAX } else { 0 }));
			v52 = v62;
			break 'b14;
		} else {
			v52 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v52;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94cd606ae88d9170(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, splat(a3.wrapping_mul(776u32) as u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 15] as u32);
			v38 = (words1(v13)[first(&v36) & 15] as u32);
			v39 = (words1(a2)[first(&v36) & 15] as u32);
			v40 = i0e10faa50cfc05b2(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94cded25c19c5478(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = icf4e1a1928d3c175(cx, fp.wrapping_add(6656), v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i957033c7960eee18(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: u32, a10: u32) -> R<1> {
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
			v36 = i61cecf82193afa45(cx, fp.wrapping_add(10752), v33, splat64(a1 as u64), a4, splat64(a6 as u64), a8, a9);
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
			v55 = i5bac8f01e32aaaa0(cx, fp.wrapping_add(10752), v44, a1, v54, a9);
			v56 = i232dda94f0145e7e(cx, fp.wrapping_add(10752), v44, a1, a4, a6, a8, a9, a10);
			v57 = ic71ca553dd665229(cx, fp.wrapping_add(10752), v44, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), splat64(a7 as u64), a8, v55, v56, a9, a10);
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

/// `consolidate_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9588ef756a9db658(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v123: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v199: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(40960), v5);
	v60 = (fp as u64).wrapping_add(57856);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = if762121b01fc084b(cx, fp.wrapping_add(40960), v5, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = id2ad57e00e046617(cx, fp.wrapping_add(40960), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 15] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = fla((fp as u64).wrapping_add(27904), 216);
			ic62394c816c78b7c(cx, fp.wrapping_add(40960), v5, v57, v71, v74, true);
			v128 = fla((fp as u64).wrapping_add(60928), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(60928), &v5, 216);
			v131 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v132 = v71.wrapping_add(4u64);
			v133 = (((v132 as u64)) as *const u32).read_unaligned();
			v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(40960), v5, v57, v133);
			v135 = fla((fp as u64).wrapping_add(36864), 64);
			id097e43695e3481e(cx, fp.wrapping_add(40960), v5, v134, v131);
			v137 = fla((fp as u64).wrapping_add(44032), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(44032), &v5, 64);
			v140 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v142 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v147 = (((v132 as u64)) as *const u32).read_unaligned();
			v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(40960), v5, v57, v147);
			(v150, v151, v152) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v155 = add_r(splat(v83.wrapping_mul(64u32).wrapping_add(v150) as u32), a30);
					v157 = clt_r(add_r(splat(v150 as u32), a30), splat(64u32 as u32));
					v160 = and_r(v157, clt_r(v155, v131));
					v161 = and_r(v5, v160);
					v162 = bic_r(v5, v160);
					v167 = lda_u32(add64(v140, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v161);
					v168 = bsl_r(v162, splat((0i64 as i32) as u32), v167);
					v170 = cne_r(v168, splat((0i64 as i32) as u32));
					v171 = bic_r(v5, v170);
					v173 = i761eaf2154378788(cx, fp.wrapping_add(40960), v5, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v174 = v151.wrapping_add(v173);
					v176 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v168.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v177 = bic_r(v5, v176);
					v179 = i761eaf2154378788(cx, fp.wrapping_add(40960), v5, bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v180 = v152.wrapping_add(v179);
					v181 = any(&v5);
					if v181 {
						v184 = v150.wrapping_add(a31);
						if v181 {
							if ((v184 < 64u32)) {
								(v150, v151, v152) = (v184, v174, v180);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v87 {
					v192 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v86) as u64 * 64)) as *const u64).read_unaligned();
					v193 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					v194 = 4u32.wrapping_mul(v83);
					(((v192.wrapping_add(((v193.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v174);
					v199 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					(((v192.wrapping_add(((v199.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95aa6b925dfa6b4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = id0d1973dec2cafbd(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i2b973e5286bdbc47(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i1ddde1eac0f87b25(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `cand_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95b0091b472f4808(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v10: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b3: {
		v2 = k;
		v52 = fla((fp as u64).wrapping_add(0), 4);
		v53 = (fp as u64).wrapping_add(0);
		v55 = add64(v52, splat64(a5.wrapping_sub(v53) as u64));
		v10 = 0u32;
		v16 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = i9d232d1bf9a844c3(cx, fp.wrapping_add(8192), v19, a0, a1, a4);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = i94b7f0921b6a54db(cx, fp.wrapping_add(15360), v30, a0, a2, a3, true, v27, a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = i94b7f0921b6a54db(cx, fp.wrapping_add(15360), v36, a0, a2, a3, false, v27, a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95c5a7e21c579cf5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95cc12b6de5499da(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v438: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v71: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v103: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v197: R<2>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v180: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v430: R<2>;
	let mut v435: R<1>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v279: R<1>;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v285: bool;
	let mut v277: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v348: R<1>;
	let mut v349: u64;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v329: u64;
	let mut v353: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v261: u64;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v396: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 4);
		v438 = (fp as u64).wrapping_add(1024);
		{ let v: R<2> = a0; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v8, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v8, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(1280), 4);
		{ let v = a1; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = a2; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(1536), 4);
		{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v8, v, |j| (((fp as u64).wrapping_add(1536)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v32 = ib62299c0e89f2593(cx, fp.wrapping_add(5632), v8, v438);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ib62299c0e89f2593(cx, fp.wrapping_add(5632), v37, v438);
				v41 = v40;
				v42 = i9692049b1b539add(cx, fp.wrapping_add(5632), v37, v438);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ib62299c0e89f2593(cx, fp.wrapping_add(5632), v37, v438);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = i9692049b1b539add(cx, fp.wrapping_add(5632), v37, v438);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<1, 2>(eor_r(v83, sub64(R([vdupq_n_u32(0); 2]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 2]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = i9692049b1b539add(cx, fp.wrapping_add(5632), v37, v438);
			v105 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = i9692049b1b539add(cx, fp.wrapping_add(5632), v157, v438);
										v162 = i9692049b1b539add(cx, fp.wrapping_add(5632), v157, v438);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = i9692049b1b539add(cx, fp.wrapping_add(5632), v185, v438);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = i9692049b1b539add(cx, fp.wrapping_add(5632), v227, v438);
													v232 = (v207 > 0u64);
													if v232 {
														v236 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v232 { u32::MAX } else { 0 }));
														v239 = v236;
														break 'b62;
													} else {
														v239 = splat(if v232 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v243 = orr_r(v239, ge64(v231, sub64(splat64(4096u64 as u64), v208)));
													v244 = and_r(v227, v243);
													v245 = bsl_r(v244, splat(if false { u32::MAX } else { 0 }), v209);
													v246 = orr_r(v210, v244);
													v247 = bic_r(v227, v246);
													v248 = any(&v247);
													if v248 {
														v251 = bsl_w(v247, add64(v208, v231), v208);
														v252 = i9692049b1b539add(cx, fp.wrapping_add(5632), v247, v438);
														v255 = bsl_w(v247, add64(v211, mul64(v252, v252)), v211);
														(v258, v259) = (v251, v255);
														break 'b74;
													} else {
														(v258, v259) = (v208, v211);
														break 'b74;
													}
												}
												if v248 {
													v261 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v247, v261, v258, v245, v246, v259);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v246, v245, v259);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v265 = ceq_r(v41, splat(2u32 as u32));
								v266 = and_r(v186, v265);
								v267 = bic_r(v186, v265);
								v268 = any(&v266);
								if v268 {
									(v279, v280, v281, v282, v283, v284) = (v266, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v285 = any(&v279);
											if v285 {
												v298 = lt64(splat64(v280 as u64), v104);
												v299 = v298;
												v300 = and_r(v279, v299);
												v301 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
												v303 = and_r(v298, v301);
												v304 = and_r(v279, v303);
												v305 = any(&v304);
												if v305 {
													v308 = i9692049b1b539add(cx, fp.wrapping_add(5632), v304, v438);
													v309 = i9692049b1b539add(cx, fp.wrapping_add(5632), v304, v438);
													v311 = ge64(v308, splat64(4294967296u64 as u64));
													v312 = and_r(v304, v311);
													v313 = bsl_r(v312, splat(if false { u32::MAX } else { 0 }), v281);
													v314 = orr_r(v282, v312);
													v315 = bic_r(v304, v314);
													v317 = lt64(splat64(0u64 as u64), v309);
													v318 = and_r(v315, v317);
													v322 = bsl_w(v318, add64(v283, splat64(1u64 as u64)), v283);
													v325 = bsl_w(v318, add64(v284, mul64(v309, v309)), v284);
													v326 = any(&v315);
													if v326 {
														v329 = v280.wrapping_add(1u64);
														(v279, v280, v281, v282, v283, v284) = (v315, v329, v313, v314, v322, v325);
														continue 'l60;
													} else {
														(v287, v288, v289, v290) = (v314, v313, v322, v325);
														break 'b71;
													}
												} else {
													(v287, v288, v289, v290) = (v282, v281, v283, v284);
													break 'b71;
												}
											} else {
												(v287, v288, v289, v290) = (v282, v281, v283, v284);
												break 'b71;
											}
										}
										v291 = bic_r(v266, v287);
										v293 = lt64(splat64(1024u64 as u64), v104);
										v294 = and_r(v291, v293);
										v295 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), v288);
										v296 = orr_r(v287, v294);
										(v273, v274, v275, v276) = (v295, v296, v289, v290);
										break 'b61;
									}
								} else {
									(v273, v274, v275, v276) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v277 = any(&v267);
							if v277 {
								'b78: {
									v333 = ceq_r(v41, splat(3u32 as u32));
									v334 = and_r(v267, v333);
									v335 = bic_r(v267, v333);
									v336 = any(&v334);
									if v336 {
										(v348, v349, v350, v351, v352) = (v334, 0u64, splat64(0u64 as u64), v273, v274);
										'l77: loop {
											'b85: {
												v353 = any(&v348);
												if v353 {
													v360 = lt64(splat64(v349 as u64), v104);
													v361 = v360;
													v362 = and_r(v348, v361);
													v363 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
													v365 = and_r(v360, v363);
													v366 = and_r(v348, v365);
													v367 = any(&v366);
													if v367 {
														'b90: {
															v370 = i9692049b1b539add(cx, fp.wrapping_add(5632), v366, v438);
															v371 = (v349 > 0u64);
															if v371 {
																v375 = bsl_r(v366, eq64(v370, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v382 = orr_r(v378, ge64(v370, sub64(splat64(8192u64 as u64), v350)));
															v383 = and_r(v366, v382);
															v384 = bsl_r(v383, splat(if false { u32::MAX } else { 0 }), v351);
															v385 = orr_r(v352, v383);
															v386 = bic_r(v366, v385);
															v387 = any(&v386);
															if v387 {
																v390 = bsl_w(v386, add64(v350, v370), v350);
																v391 = i9692049b1b539add(cx, fp.wrapping_add(5632), v386, v438);
																v394 = v390;
																break 'b93;
															} else {
																v394 = v350;
																break 'b93;
															}
														}
														if v387 {
															v396 = v349.wrapping_add(1u64);
															(v348, v349, v350, v351, v352) = (v386, v396, v394, v384, v385);
															continue 'l77;
														} else {
															(v355, v356) = (v385, v384);
															break 'b85;
														}
													} else {
														(v355, v356) = (v352, v351);
														break 'b85;
													}
												} else {
													(v355, v356) = (v352, v351);
													break 'b85;
												}
											}
											v357 = bic_r(v334, v355);
											v358 = any(&v357);
											if v358 {
												v399 = iae79ef9d6bc7433f(cx, fp.wrapping_add(5632), v357, v66, v67, v42);
												v401 = bsl_w(v357, v399, v275);
												v402 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(5632), v357, v42, v42);
												v404 = lt64(v103, v42);
												v405 = bic_r(v357, v404);
												v407 = lt64(v402, v103);
												v408 = bic_r(v405, v407);
												v411 = bsl_w(v357, bsl_w(v405, bsl_w(v408, v103, v402), v42), v276);
												(v341, v342, v343, v344) = (v356, v355, v401, v411);
												break 'b78;
											} else {
												(v341, v342, v343, v344) = (v356, v355, v275, v276);
												break 'b78;
											}
										}
									} else {
										(v341, v342, v343, v344) = (v273, v274, v275, v276);
										break 'b78;
									}
								}
								v345 = bsl_r(v335, splat(if false { u32::MAX } else { 0 }), v341);
								v346 = orr_r(v342, v335);
								(v190, v191, v192, v193) = (v346, v345, v343, v344);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v274, v273, v275, v276);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v414 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v415 = ceq_r(v414, R([vdupq_n_u32(0); 1]));
					v416 = v415;
					v417 = bic_r(v194, v416);
					v418 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v421 = orr_r(v415, cne_r(v418, a2));
					v422 = and_r(v194, v421);
					v423 = bsl_r(v422, splat(if false { u32::MAX } else { 0 }), v191);
					v424 = orr_r(v190, v422);
					v425 = bic_r(v194, v424);
					v426 = any(&v425);
					if v426 {
						sta_u64(a3, v425, v42);
						v430 = add64(a3, splat64(8u64 as u64));
						sta_u64(v430, v425, v192);
						sta_u64(add64(a3, splat64(16u64 as u64)), v425, v193);
						v435 = bsl_r(v425, splat(if true { u32::MAX } else { 0 }), v423);
						v45 = v435;
						break 'b5;
					} else {
						v45 = v423;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95fd05e84998c9d9(cx: &Cx, fp: *mut u8, k: R<1>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9624b146d5280d1b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<2>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i9f7c4de7e6e2c6ef(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ie68c4c765a5a1558(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R([{ let r = 0usize; vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)) }]);
								v58 = ic22dbe6eea361a41(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 1]))))), v61);
									v74 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = ie68c4c765a5a1558(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											i0367761b1be4bb80(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v108 as u64), mul64(splat64(4u64 as u64), cat_w(a7, R([vdupq_n_u32(0); 1]))))), v47, splat((-1i64 as i32) as u32));
							ifcc0439119570cb0(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96359c6ef561cd41(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v17: R<1>;
	let mut v26: R<2>;
	let mut v28: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	v1 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v10 = i67e7c48940ce01e9(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v12, v13, v14) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v21 = clt_r(splat(v13 as u32), v10);
				v22 = and_r(v12, v21);
				v23 = any(&v22);
				if v23 {
					v26 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v22, splat64((0i64 as i64) as u64), o)); }
					v28 = a1.wrapping_add(72u64);
					v29 = i150b1e29a6aa6e1e(cx, fp.wrapping_add(25088), v22, a0, v9, v28, a2);
					v30 = i8d6bb0f22ee2672e(cx, fp.wrapping_add(25088), v22, splat64(a0 as u64), splat64(v9 as u64), splat64(v28 as u64), v29, splat(v13 as u32), v26);
					v32 = ceq_r(v30, splat(6u32 as u32));
					v33 = and_r(v22, v32);
					v34 = bsl_r(v33, splat(1u32 as u32), v14);
					if v23 {
						v37 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v22, v37, v34);
						continue 'l1;
					} else {
						v17 = v34;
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
		return cne_r(v17, splat(0u32 as u32));
	}
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i965049c8eaf379b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i1c86176e51c8829d(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i968e3748564db05d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v11: R<1>;
	let mut v40: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v147: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v179: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v281: R<1>;
	let mut v282: u32;
	let mut v283: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v284: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v290: bool;
	let mut v286: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v303: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v538: bool;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v383: R<1>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v390: bool;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v522: u32;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v422: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: u32;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v430: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v456: u64;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v466: u32;
	let mut v471: R<1>;
	let mut v477: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v482: R<1>;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v519: u32;
	let mut v485: bool;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v487: R<2>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v488: R<2>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v516: u32;
	'b3: {
		v11 = k;
		v40 = 0u64;
		v52 = fla((fp as u64).wrapping_add(512), 80);
		v53 = fla((fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v11) & 15] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v11, v56);
		v58 = any(&v57);
		if v58 {
			i190f618913fd0243(cx, fp.wrapping_add(9216), v11, a0, a1);
			v61 = fla((fp as u64).wrapping_add(17920), 80);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(17920), &v11, 80);
			break 'b3;
		} else {
			i4a01fd341d1b4231(cx, fp.wrapping_add(9216), v11, v54, a1);
			v65 = fla((fp as u64).wrapping_add(17920), 80);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(17920), &v11, 80);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(512), (fp as u64).wrapping_add(3072), &v11, 80);
	v70 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v11, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v11, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v11, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v11, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v11, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v11, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v11, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(360u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v11, v112);
	v114 = bic_r(v11, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<1, 2>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64_o(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v40 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(352u64 as u64));
						sta_u64(v170, v164, mul64(shr64(add64(add64(v159, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v179 = i795e960e42ed77d2(cx, fp.wrapping_add(9216), v164, a0, 0u32);
						v190 = lda_u32_o(add64(v70, add64(v159, mul64(splat64(4u64 as u64), cat_w(and_r((lo::<1, 2>(shr64(mul64(v179, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168), R([vdupq_n_u32(0); 1]))))), v164);
						sta_u32(v93, v164, v190);
						v193 = lda_u32(add64(v70, splat64(332u64 as u64)), v164);
						sta_u32(v95, v164, v193);
						v195 = orr_r(v163, v164);
						v131 = v195;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v198 = lda_u32(v102, v132);
				v199 = cne_r(v198, splat(0u32 as u32));
				v200 = v199;
				v201 = and_r(v132, v200);
				v202 = any(&v201);
				if v202 {
					v205 = iea966fad8754fe00(cx, fp.wrapping_add(9216), v201, a0, a1);
					v207 = bsl_r(v201, ceq_r(v205, R([vdupq_n_u32(0); 1])), v199);
					v210 = v207;
					break 'b20;
				} else {
					v210 = v199;
					break 'b20;
				}
			}
			'b23: {
				v211 = v210;
				v212 = and_r(v132, v211);
				v213 = any(&v212);
				if v213 {
					v215 = lda_u32(v93, v212);
					sta_u32(v95, v212, v215);
					v217 = orr_r(v131, v212);
					v220 = v217;
					break 'b23;
				} else {
					v220 = v131;
					break 'b23;
				}
			}
			v221 = bic_r(v132, v220);
			v222 = any(&v221);
			if v222 {
				v224 = ie7ea93850638f76c(cx, fp.wrapping_add(9216), v221, a0, v52);
				v225 = v224;
				v226 = and_r(v221, v225);
				v227 = orr_r(v220, v226);
				v228 = bic_r(v221, v227);
				v229 = any(&v228);
				if v229 {
					v232 = lda_u32(v102, v228);
					v234 = ceq_r(v232, splat(0u32 as u32));
					v235 = and_r(v228, v234);
					v236 = orr_r(v227, v235);
					v237 = bic_r(v228, v236);
					v238 = any(&v237);
					if v238 {
						(v243, v244) = (v237, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v245 = any(&v243);
								if v245 {
									'b36: {
										v247 = lda_u32(v102, v243);
										v248 = clt_r(v244, v247);
										v250 = and_r(v248, clt_r(v244, v84));
										v251 = v250;
										v252 = and_r(v243, v251);
										v253 = any(&v252);
										if v253 {
											v258 = lda_u8(add64(v72, cat_w(v244, R([vdupq_n_u32(0); 1]))), v252);
											v259 = v258;
											v261 = lda_u64(add64(a0, splat64(280u64 as u64)), v252);
											v268 = bsl_r(v252, ceq_r(v259, and_r((lo::<1, 2>(shrv64(v261, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v244), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v250);
											v271 = v268;
											break 'b36;
										} else {
											v271 = v250;
											break 'b36;
										}
									}
									v272 = v271;
									v273 = and_r(v243, v272);
									v274 = any(&v273);
									if v274 {
										v277 = bsl_r(v273, add_r(v244, splat(1u32 as u32)), v244);
										v278 = bic_r(v273, v236);
										(v243, v244) = (v278, v277);
										continue 'l30;
									} else {
										(v281, v282, v283) = (v237, 0u32, v236);
										break 'b35;
									}
								} else {
									(v281, v282, v283) = (v237, 0u32, v236);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v284 = any(&v281);
									if v284 {
										'b44: {
											v290 = (v282 < 2u32);
											if v290 {
												v293 = lda_u32(v102, v281);
												v295 = bsl_r(v281, clt_r(v244, v293), splat(if v290 { u32::MAX } else { 0 }));
												v298 = v295;
												break 'b44;
											} else {
												v298 = splat(if v290 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v299 = v298;
										v300 = and_r(v281, v299);
										v301 = any(&v300);
										if v301 {
											'b54: {
												v303 = (v282 == 1u32);
												if v303 {
													v306 = lda_u32(v102, v300);
													v308 = bsl_r(v300, ceq_r(v306, splat(1u32 as u32)), splat(if v303 { u32::MAX } else { 0 }));
													v311 = v308;
													break 'b54;
												} else {
													v311 = splat(if v303 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v313 = and_r(v311, ne64(v74, splat64(0u64 as u64)));
												v316 = and_r(v313, cne_r(v76, splat(2u32 as u32)));
												v317 = and_r(v300, v316);
												v318 = any(&v317);
												if v318 {
													v321 = lda_u64(add64(a0, splat64(280u64 as u64)), v317);
													v325 = i6706a8d0c988bf7b(cx, fp.wrapping_add(9216), v317, v74, and_r((lo::<1, 2>(shr64(v321, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v327 = ne64(v325, splat64(0u64 as u64));
													v328 = and_r(v317, v327);
													v329 = any(&v328);
													if v329 {
														'b69: {
															v336 = fla((fp as u64).wrapping_add(6400), 4);
															v337 = i795e960e42ed77d2(cx, fp.wrapping_add(9216), v328, a0, 0u32);
															v338 = fla((fp as u64).wrapping_add(6656), 4);
															v339 = (l64(v325)[first(&v328) & 15] as u64);
															v341 = eq64(v325, splat64(v339 as u64));
															v342 = bic_r(v328, v341);
															v343 = any(&v342);
															if v343 {
																ifdccf45a093d9c3c(cx, fp.wrapping_add(9216), v328, v325, v337);
																v347 = fla((fp as u64).wrapping_add(10752), 4);
																cpyw((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(10752), &v328, 8);
																break 'b69;
															} else {
																i1774e44cece6aaf0(cx, fp.wrapping_add(9216), v328, v339, v337);
																v351 = fla((fp as u64).wrapping_add(10752), 4);
																cpyw((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(10752), &v328, 8);
																break 'b69;
															}
														}
														cpyw((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(6656), &v328, 8);
														sta_u32(v97, v328, splat(5u32 as u32));
														v356 = add64(a0, splat64(340u64 as u64));
														v358 = add64(v325, splat64(136u64 as u64));
														v360 = sub64(v358, v74);
														sta_u32(v356, v328, (lo::<1, 2>(({ let w0 = l64(v360); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))));
														v364 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6400)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														sta_u32(v93, v328, v364);
														v366 = fla((fp as u64).wrapping_add(6528), 4);
														v367 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(6528)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														sta_u32(v95, v328, v367);
														v369 = orr_r(v283, v328);
														v332 = v369;
														break 'b64;
													} else {
														v332 = v283;
														break 'b64;
													}
												} else {
													v332 = v283;
													break 'b64;
												}
											}
											'b71: {
												v333 = bic_r(v300, v332);
												v334 = any(&v333);
												if v334 {
													v371 = fla((fp as u64).wrapping_add(9216), 80);
													cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v333, 80);
													v373 = fla((fp as u64).wrapping_add(9280), 80);
													v374 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v375 = v374;
													v376 = bic_r(v333, v375);
													v377 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v379 = lda_u32(add64(v377, splat64(36u64 as u64)), v376);
													v380 = bsl_r(v376, v379, splat(0u32 as u32));
													(v387, v388, v389) = (v333, 0u32, v332);
													'l70: loop {
														v390 = any(&v387);
														if v390 {
															v393 = clt_r(splat(v388 as u32), v380);
															v394 = and_r(v387, v393);
															v395 = any(&v394);
															if v395 {
																'b80: {
																	v398 = ia753f02077f7267c(cx, fp.wrapping_add(9216), v394, v52, v388);
																	v400 = lda_u32(add64(v398, splat64(0u64 as u64)), v394);
																	v402 = lda_u32(add64(v398, splat64(4u64 as u64)), v394);
																	v403 = (v282 == 0u32);
																	if v403 {
																		v406 = ceq_r(v402, splat(2u32 as u32));
																		v407 = v406;
																		v408 = and_r(v394, v407);
																		v409 = lda_u32(v102, v408);
																		v412 = and_r(and_r(v406, cge_r(v400, v409)), splat(1));
																		v422 = v412;
																		break 'b80;
																	} else {
																		v414 = ceq_r(v402, splat(0u32 as u32));
																		v415 = v414;
																		v416 = and_r(v394, v415);
																		v417 = lda_u32(v102, v416);
																		v420 = and_r(and_r(v414, ceq_r(v400, v417)), splat(1));
																		v422 = v420;
																		break 'b80;
																	}
																}
																v423 = cne_r(v422, R([vdupq_n_u32(0); 1]));
																(v425, v426, v427) = (v394, 0u32, v423);
																'l81: loop {
																	'b86: {
																		v428 = any(&v425);
																		if v428 {
																			v439 = lda_u32(v102, v425);
																			v442 = and_r(clt_r(splat(v426 as u32), v439), v427);
																			v443 = and_r(v425, v442);
																			v444 = any(&v443);
																			if v444 {
																				v447 = add64(v398, splat64(8u64 as u64));
																				v451 = lda_u16(add64(v447, splat64(((2u32.wrapping_mul(v426) as u64)) as u64)), v443);
																				v452 = v451;
																				v454 = lda_u64(add64(a0, splat64(280u64 as u64)), v443);
																				v456 = (4u32.wrapping_mul(v426) as u64);
																				v461 = bsl_r(v443, ceq_r(v452, and_r((lo::<1, 2>(shr64(v454, (v456 as u32) % 64))), splat(15u32 as u32))), v427);
																				v462 = bic_r(v443, v389);
																				v463 = any(&v462);
																				if v463 {
																					v466 = v426.wrapping_add(1u32);
																					(v425, v426, v427) = (v462, v466, v461);
																					continue 'l81;
																				} else {
																					v430 = v461;
																					break 'b86;
																				}
																			} else {
																				v430 = v427;
																				break 'b86;
																			}
																		} else {
																			v430 = v427;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v431 = bic_r(v394, v389);
																		v433 = ceq_r(v430, R([vdupq_n_u32(0); 1]));
																		v434 = and_r(v431, v433);
																		v435 = bic_r(v431, v434);
																		v436 = bic_r(v435, v389);
																		v437 = any(&v436);
																		if v437 {
																			if v403 {
																				sta_u32(v97, v436, splat(4u32 as u32));
																				ie38eb73ac310cdfe(cx, fp.wrapping_add(9216), v436, a0, v398);
																				v477 = orr_r(v389, v436);
																				v471 = v477;
																				break 'b93;
																			} else {
																				if v437 {
																					(v482, v483, v484) = (v436, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v485 = any(&v482);
																							if v485 {
																								v501 = lda_u32(v102, v482);
																								v503 = clt_r(splat(v483 as u32), v501);
																								v504 = and_r(v482, v503);
																								v505 = any(&v504);
																								if v505 {
																									v508 = i795e960e42ed77d2(cx, fp.wrapping_add(9216), v504, a0, v483);
																									v510 = ia36bd51a904162b8(cx, fp.wrapping_add(9216), v504, v70, 0u32, v484, v508);
																									v511 = bsl_w(v504, v510, v484);
																									v512 = bic_r(v504, v389);
																									v513 = any(&v512);
																									if v513 {
																										v516 = v483.wrapping_add(1u32);
																										(v482, v483, v484) = (v512, v516, v511);
																										continue 'l98;
																									} else {
																										v487 = v511;
																										break 'b103;
																									}
																								} else {
																									v487 = v484;
																									break 'b103;
																								}
																							} else {
																								v487 = v484;
																								break 'b103;
																							}
																						}
																						v488 = ibcbd3c16d4f7898b(cx, fp.wrapping_add(9216), v436, v70, 0u32, v388, v487);
																						sta_u32(v97, v436, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v436, splat(v388 as u32));
																						sta_u32(v93, v436, (lo::<1, 2>(shr64(v488, (32u64 as u32) % 64))));
																						v495 = lda_u32(v93, v436);
																						sta_u32(v95, v436, add_r(v495, (lo::<1, 2>(v488))));
																						v499 = orr_r(v389, v436);
																						v471 = v499;
																						break 'b93;
																					}
																				} else {
																					v471 = v389;
																					break 'b93;
																				}
																			}
																		} else {
																			v471 = v389;
																			break 'b93;
																		}
																	}
																	v472 = bic_r(v394, v471);
																	v473 = any(&v472);
																	if v473 {
																		v519 = v388.wrapping_add(1u32);
																		(v387, v388, v389) = (v472, v519, v471);
																		continue 'l70;
																	} else {
																		v383 = v471;
																		break 'b71;
																	}
																}
															} else {
																v383 = v389;
																break 'b71;
															}
														} else {
															v383 = v389;
															break 'b71;
														}
													}
												} else {
													v383 = v332;
													break 'b71;
												}
											}
											v384 = bic_r(v300, v383);
											v385 = any(&v384);
											if v385 {
												v522 = v282.wrapping_add(1u32);
												(v281, v282, v283) = (v384, v522, v383);
												continue 'l35;
											} else {
												v286 = v383;
												break 'b43;
											}
										} else {
											v286 = v283;
											break 'b43;
										}
									} else {
										v286 = v283;
										break 'b43;
									}
								}
								v287 = bic_r(v237, v286);
								v288 = any(&v287);
								if v288 {
									v526 = ceq_r(v244, splat(0u32 as u32));
									v527 = and_r(v287, v526);
									v528 = orr_r(v286, v527);
									v529 = bic_r(v287, v528);
									v530 = any(&v529);
									if v530 {
										(v535, v536, v537) = (v529, v78, v80);
										'l53: loop {
											'b61: {
												v538 = any(&v535);
												if v538 {
													v546 = clt_r(v536, v537);
													v547 = and_r(v535, v546);
													v548 = any(&v547);
													if v548 {
														v553 = add_r(v536, R([{ let r = 0usize; vshlq_u32(sub_r(v537, v536).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
														v554 = ica9a30513260645a(cx, fp.wrapping_add(9216), v547, a0, v52, v553, v244);
														v556 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v554.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v557 = and_r(v547, v556);
														v558 = bic_r(v547, v556);
														v560 = bsl_r(v557, add_r(v553, splat(1u32 as u32)), v536);
														v561 = bsl_r(v558, v553, v537);
														v562 = bic_r(v547, v528);
														(v535, v536, v537) = (v562, v560, v561);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v529, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v529, v244);
											sta_u32(v93, v529, v536);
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
	} else {
		return ;
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9692049b1b539add(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: u32;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v53 = fla((fp as u64).wrapping_add(0), 4);
	v54 = (fp as u64).wrapping_add(0);
	v55 = a0.wrapping_sub(v54);
	v56 = add64(v53, splat64(v55 as u64));
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u64;
	(v13, v14, v15, v16, v17) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v5);
	'l1: loop {
		'b6: {
			v18 = ib62299c0e89f2593(cx, fp.wrapping_add(1536), v13, a0);
			v19 = v18;
			v21 = cat_w(and_r(v19, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
			v22 = (v14 as u64);
			v25 = bsl_w(v13, orr_r(v15, shl64(v21, (v22 as u32) % 64)), v15);
			v28 = ceq_r(and_r(v19, splat(128u32 as u32)), splat(0u32 as u32));
			v29 = and_r(v13, v28);
			v30 = bsl_w(v29, v25, v16);
			v31 = orr_r(v17, v29);
			v32 = bic_r(v13, v31);
			v33 = any(&v32);
			if v33 {
				v38 = v14.wrapping_add(7u32);
				if v33 {
					if ((v38 < 64u32)) {
						(v13, v14, v15, v16, v17) = (v32, v38, v25, v30, v31);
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
			v35 = bic_r(v2, v31);
			v36 = any(&v35);
			if v36 {
				{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v35, v, |j| (((fp as u64).wrapping_add(0).wrapping_add((v55 as u64)).wrapping_add(512u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
				v48 = bsl_w(v35, splat64(0u64 as u64), v30);
				v51 = v48;
				break 'b11;
			} else {
				v51 = v30;
				break 'b11;
			}
		}
		return v51;
	}
}

