//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib11d45c1799410b1(cx: Cx) {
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
	ie61c243f868b344a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib145b9964e8c360d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = if5fe43c2ab203f9a(cx, fp.wrapping_add(3072), v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = if5fe43c2ab203f9a(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = if5fe43c2ab203f9a(cx, fp.wrapping_add(3072), v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i4e3e8a02d2011f9d(cx, fp.wrapping_add(0), v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib196dbb1d6a22898(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v148: R<1>;
	'b5: {
		v5 = k;
		v151 = fla((fp as u64).wrapping_add(0), 4);
		v152 = (fp as u64).wrapping_add(0);
		v153 = a2.wrapping_sub(v152);
		v154 = add64(v151, splat64(v153 as u64));
		v21 = idacb3711ce162660(cx, fp.wrapping_add(5120), v5, a0, a1);
		v24 = cne_r(and_r(v21, splat(65535u32 as u32)), splat(44u32 as u32));
		v25 = and_r(v5, v24);
		v26 = bic_r(v5, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(4608), 4);
			zrow((fp as u64).wrapping_add(4608), &v26, 24);
			v31 = lda_u64(a0, v26);
			{ let v: R<2> = v31; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v26, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v26, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v33 = fla((fp as u64).wrapping_add(4864), 4);
			v34 = add64(a0, splat64(8u64 as u64));
			v35 = lda_u64(v34, v26);
			v36 = add64(a0, splat64(40u64 as u64));
			v37 = lda_u64(v34, v26);
			v38 = i1cac9258db46ba98(cx, fp.wrapping_add(6656), v26, v35, v36, v37, a1);
			{ let v = v38; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4864)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v26, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4864)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v40 = fla((fp as u64).wrapping_add(4992), 4);
			v41 = lda_u64(v34, v26);
			v42 = lda_u64(v34, v26);
			v43 = i3fa8650a684be96b(cx, fp.wrapping_add(6656), v26, v41, v36, v42, a1);
			{ let v = v43; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4992)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v26, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(4992)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v45 = fla((fp as u64).wrapping_add(5120), 4);
			{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v26, v, |j| (((fp as u64).wrapping_add(5120)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
			v47 = fla((fp as u64).wrapping_add(5632), 4);
			cpyw((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(4608), &v26, 24);
			v49 = fla((fp as u64).wrapping_add(1536), 4);
			cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(5632), &v26, 24);
			v52 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v54 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r))));
			v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r))));
			v57 = clt_r(v54, v56);
			v58 = v57;
			v59 = and_r(v26, v58);
			v61 = add64(v52, cat_w(v54, R([vdupq_n_u32(0); 1])));
			v62 = lda_u8(v61, v59);
			v65 = and_r(v57, ceq_r(v62, splat((45i64 as i32) as u32)));
			v66 = lda_u8(v61, v59);
			v68 = ceq_r(v66, splat((45i64 as i32) as u32));
			v69 = v68;
			v70 = bic_r(v59, v69);
			v71 = lda_u8(v61, v70);
			v76 = and_r(v57, orr_r(v68, ceq_r(v71, splat((43i64 as i32) as u32))));
			v77 = and_r(v26, v76);
			v79 = bsl_r(v77, add_r(v54, splat(1u32 as u32)), v54);
			v81 = ceq_r(v79, v56);
			v82 = and_r(v26, v81);
			v83 = orr_r(v25, v82);
			v84 = bic_r(v26, v83);
			v85 = any(&v84);
			if v85 {
				v90 = v65;
				v91 = bic_r(v84, v90);
				v92 = bsl_w(v91, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v95, v96, v97, v98, v99) = (v84, v79, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v83);
				'l6: loop {
					'b11: {
						v100 = any(&v95);
						if v100 {
							v109 = clt_r(v96, v56);
							v110 = and_r(v95, v109);
							v111 = any(&v110);
							if v111 {
								v116 = lda_u8(add64(v52, cat_w(v96, R([vdupq_n_u32(0); 1]))), v110);
								v118 = sub_r(v116, splat(48u32 as u32));
								v119 = cgt_r(v118, splat(9u32 as u32));
								v120 = v119;
								v121 = bic_r(v110, v120);
								v122 = cat_w(v118, R([vdupq_n_u32(0); 1]));
								v123 = sub64(v92, v122);
								v127 = orr_r(v119, lt64(({ let w0 = l64(v123); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v97));
								v128 = and_r(v110, v127);
								v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v98);
								v130 = orr_r(v99, v128);
								v131 = bic_r(v110, v130);
								v134 = bsl_w(v131, add64(mul64(v97, splat64(10u64 as u64)), v122), v97);
								v135 = any(&v131);
								if v135 {
									v139 = bsl_r(v131, add_r(v96, splat(1u32 as u32)), v96);
									(v95, v96, v97, v98, v99) = (v131, v139, v134, v129, v130);
									continue 'l6;
								} else {
									(v102, v103, v104) = (v130, v134, v129);
									break 'b11;
								}
							} else {
								(v102, v103, v104) = (v99, v97, v98);
								break 'b11;
							}
						} else {
							(v102, v103, v104) = (v99, v97, v98);
							break 'b11;
						}
					}
					v105 = bic_r(v84, v102);
					v106 = any(&v105);
					if v106 {
						v142 = bic_r(v105, v90);
						v144 = sub64(splat64(0u64 as u64), v103);
						{ let v: R<2> = bsl_w(v142, v103, v144); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v105, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v105, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v148 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v104);
						v88 = v148;
						break 'b5;
					} else {
						v88 = v104;
						break 'b5;
					}
				}
			} else {
				v88 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v88 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v88;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1a62b5e73ffe081(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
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
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 376);
			v22 = fla((fp as u64).wrapping_add(40192), 376);
			v23 = (fp as u64).wrapping_add(52224);
			i8c352619892a71d7(cx, fp.wrapping_add(76800), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(94720);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v23 as u64); 8], &v1, 376);
			v28 = fla((fp as u64).wrapping_add(40496), 376);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40472), 376);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40456), 376);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40464), 376);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(64512), 376);
			cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40192), &v1, 376);
			v38 = fla((fp as u64).wrapping_add(20224), 376);
			cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(64512), &v1, 376);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20224), &v1, 376);
			v41 = i05aaad8d29f16f2f(cx, fp.wrapping_add(33280), v1, v21);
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
								v62 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, splat64(a4 as u64)), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, splat64(a5 as u64)), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = i71f9f898b0451e24(cx, fp.wrapping_add(33280), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<1, 2>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i05aaad8d29f16f2f(cx, fp.wrapping_add(33280), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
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

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1cdc92c49f13fcb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words1(v19); let ys = words1(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1d9f4ea9d9e49ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i95c6d5d6e86f85a3(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e825e55e168d99(cx: Cx) {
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
	i879f3d8049f488c4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib217aa5591a93c69(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v227: R<2>;
	let mut v229: u64;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v273: R<2>;
	let mut v274: i32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v320: u32;
	let mut v321: u64;
	let mut v323: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(32256), v8);
	v67 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(32256), v8, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(32256), v8, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v8, v111);
			v113 = bic_r(v8, v112);
			v114 = any(&v113);
			if v114 {
				v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v118 = i3da52405010071fc(cx, fp.wrapping_add(32256), v113, v64, v117);
				v120 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = i3da52405010071fc(cx, fp.wrapping_add(32256), v113, v64, v120);
				v123 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v125 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = id091bed937bb00b8(cx, fp.wrapping_add(32256), v113, v118, v121, v104, v123, v125);
				v127 = mul_r(splat(8u32 as u32), v104);
				v130 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(3u32 as u32))));
				v133 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v130), 1);
				v134 = ceq_r(v126, splat(4294967295u32 as u32));
				v137 = orr_r(v134, ceq_r(v133, splat(268435455u32 as u32)));
				v138 = and_r(v113, v137);
				v139 = orr_r(v112, v138);
				v140 = bic_r(v113, v139);
				v141 = any(&v140);
				if v141 {
					v146 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(5u32 as u32))));
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v146), 1);
					v152 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(0u32 as u32))));
					v155 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v152), 1);
					v156 = mul_r(splat(8u32 as u32), v155);
					v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v156, splat(2u32 as u32))));
					v162 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v140, v159), 1);
					v165 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(1u32 as u32))));
					v168 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v165), 1);
					v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v156, splat(1u32 as u32))));
					v174 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v140, v171), 1);
					v175 = cne_r(v149, splat(6u32 as u32));
					v176 = ceq_r(v149, splat(6u32 as u32));
					v177 = ceq_r(v149, splat(7u32 as u32));
					v178 = orr_r(v176, v177);
					v179 = v177;
					v180 = and_r(v140, v179);
					v181 = bic_r(v140, v179);
					v184 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(6u32 as u32))));
					v187 = ldg_u32_o(base_on(&v180, 0u64.wrapping_add((v121 as u64))), ix_on(v180, v184), 1);
					v188 = bsl_r(v181, v133, v187);
					v190 = ceq_r(v188, splat(268435455u32 as u32));
					v191 = and_r(v140, v190);
					v192 = orr_r(v139, v191);
					v193 = bic_r(v140, v192);
					v194 = any(&v193);
					if v194 {
						v197 = add_r(splat(2u32 as u32), v126);
						v201 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v78 as u64))) as *const u32, v197.0[r], v193.0[r])));
						v202 = i26aa269383ae28bc(cx, fp.wrapping_add(32256), v193, v64, v201);
						(v205, v206) = (v193, 0u32);
						'l14: loop {
							'b19: {
								v207 = any(&v205);
								if v207 {
									v214 = clt_r(splat(v206 as u32), v174);
									v215 = and_r(v205, v214);
									v216 = any(&v215);
									if v216 {
										'b24: {
											v219 = i40b9448b038e4a44(cx, fp.wrapping_add(32256), v215, v64, v162, v168, v206);
											v220 = v206.wrapping_add(1u32);
											v222 = clt_r(splat(v220 as u32), v174);
											v223 = and_r(v215, v222);
											v224 = any(&v223);
											if v224 {
												v227 = fla((fp as u64).wrapping_add(23808), 128);
												v229 = ((v206 as u64)).wrapping_mul(8u64);
												stj_u64(v223, v219, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v229 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b24;
											} else {
												break 'b24;
											}
										}
										'b30: {
											v234 = v175;
											v235 = and_r(v215, v234);
											v236 = any(&v235);
											if v236 {
												i85863e8d580394d4(cx, fp.wrapping_add(32256), v235, v202, v133, splat(v206 as u32), v219);
												break 'b30;
											} else {
												break 'b30;
											}
										}
										'b36: {
											v241 = v178;
											v242 = and_r(v215, v241);
											v243 = any(&v242);
											if v243 {
												v246 = ceq_r(splat(v220 as u32), v174);
												v247 = and_r(v242, v246);
												v248 = bic_r(v242, v246);
												v251 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(2u32 as u32))));
												v254 = ld_u32(base_on(&v247, 0u64.wrapping_add((v121 as u64))), ix_on(v247, v251), 1);
												i85863e8d580394d4(cx, fp.wrapping_add(32256), v242, v202, v188, splat(v206 as u32), bsl_w(v248, v219, cat_w(sub_r(splat(4294967295u32 as u32), v254), R([vdupq_n_u32(0); 1]))));
												break 'b36;
											} else {
												break 'b36;
											}
										}
										v261 = bic_r(v215, v192);
										v262 = any(&v261);
										if v262 {
											(v205, v206) = (v261, v220);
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
							'b25: {
								v209 = v175;
								v210 = and_r(v193, v209);
								v211 = any(&v210);
								if v211 {
									v266 = ((-1i64 as i32) as u32);
									v268 = lda_u64(add64(v202, splat64(600u64 as u64)), v210);
									v273 = add64(v202, add64(v268, cat_w(mul_r(splat(4u32 as u32), v133), R([vdupq_n_u32(0); 1]))));
									v274 = (v266 as i32);
									sta_u32_o(v273, v210, splat(v274 as u32));
									i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(33792), v210, v202, v133, splat(v274 as u32));
									break 'b25;
								} else {
									break 'b25;
								}
							}
							'b31: {
								v279 = v178;
								v280 = and_r(v193, v279);
								v281 = any(&v280);
								if v281 {
									v284 = lda_u64(add64(v202, splat64(600u64 as u64)), v280);
									sta_u32_o(add64(v202, add64(v284, cat_w(mul_r(splat(4u32 as u32), v188), R([vdupq_n_u32(0); 1])))), v280, splat((1i64 as i32) as u32));
									i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(33792), v280, v202, v188, splat((1i64 as i32) as u32));
									break 'b31;
								} else {
									break 'b31;
								}
							}
							if ((v125 != 4u32)) {
								return ;
							} else {
								if v194 {
									v298 = (fp as u64).wrapping_add(27904);
									v299 = v78.wrapping_add(40u64);
									v300 = (((v299 as u64)) as *const u32).read_unaligned();
									v301 = i3da52405010071fc(cx, fp.wrapping_add(32256), v193, v64, v300);
									v302 = (fp as u64).wrapping_add(29696);
									i6ae44a80434143d0(cx, fp.wrapping_add(32256), v193, v78, v121, v301, 2u32, v123, v125, 0u64);
									v304 = (fp as u64).wrapping_add(35840);
									core::ptr::copy((v304 as u64) as *const u8, (v302 as u64) as *mut u8, 56);
									core::ptr::copy((v302 as u64) as *const u8, (v298 as u64) as *mut u8, 56);
									v307 = (((v299 as u64)) as *const u32).read_unaligned();
									v308 = i3da52405010071fc(cx, fp.wrapping_add(32256), v193, v64, v307);
									v309 = fla((fp as u64).wrapping_add(23808), 128);
									v310 = sub_r(v174, splat(1u32 as u32));
									v311 = R(core::array::from_fn(|r| vshlq_u32(v126.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
									id0d5c72fe8019846(cx, fp.wrapping_add(32256), v193, splat64(v64 as u64), splat64(v118 as u64), splat64(v298 as u64), splat64(v308 as u64), v126, v309, v310, splat(if true { u32::MAX } else { 0 }), orr_r(v311, add_r(v188, splat(1u32 as u32))));
									v315 = bic_r(v193, v279);
									{ let i = words1(v146); stj_u32(v193, bsl_r(v315, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v281 {
										v320 = (((v299 as u64)) as *const u32).read_unaligned();
										v321 = i3da52405010071fc(cx, fp.wrapping_add(32256), v280, v64, v320);
										v323 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i4227ef1a68b7d81c(cx, fp.wrapping_add(32256), v280, splat64(v321 as u64), splat(v323 as u32), v126, v202, v188);
										return ;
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
		}
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib229f7ca1ef638d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	'b5: {
		v1 = k;
		v14 = iac98dd85630c7184(cx, fp.wrapping_add(6656), v1, a0, a1);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		stj_u64(v1, splat64(v19 as u64), |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = a0.wrapping_add(8u64);
		v23 = (((v22 as u64)) as *const u64).read_unaligned();
		v24 = a0.wrapping_add(40u64);
		v25 = (((v22 as u64)) as *const u64).read_unaligned();
		v26 = i1c955bbcb1bca889(cx, fp.wrapping_add(8192), v1, v23, v24, v25, a1);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = (((v22 as u64)) as *const u64).read_unaligned();
		v30 = (((v22 as u64)) as *const u64).read_unaligned();
		v31 = icfc1c7de55cdbe49(cx, fp.wrapping_add(8192), v1, v29, v24, v30, a1);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = iac98dd85630c7184(cx, fp.wrapping_add(7680), v53, a0, a1);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = (((v22 as u64)) as *const u64).read_unaligned();
							v79 = (((v22 as u64)) as *const u64).read_unaligned();
							v80 = ibd0ad996606ab094(cx, fp.wrapping_add(6656), v71, v78, v24, v79, a1);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = i4893506f76eba8ef(cx, fp.wrapping_add(5632), v1, splat64(a0 as u64), a1, add64(v16, splat64(24u64 as u64)));
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib239656440a11db2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v12: bool;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v30: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v12 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u32).read_unaligned();
		if v12 {
			v30 = a2;
			break 'b3;
		} else {
			v22 = v14.wrapping_sub(v16);
			v24 = clt_r(a2, splat(v22 as u32));
			v25 = and_r(v0, v24);
			v26 = add_r(splat(v16 as u32), a2);
			v27 = bic_r(v0, v25);
			v28 = any(&v27);
			if v28 {
				v32 = sub_r(a2, splat(v22 as u32));
				(v35, v36, v37, v38, v39, v40) = (v27, splat(v18 as u32), splat(v7 as u32), v32, v26, v25);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v19 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla((fp as u64).wrapping_add(6912), 80);
									v55 = fla((fp as u64).wrapping_add(9472), 80);
									iab01d58d32b19110(cx, fp.wrapping_add(13312), v50, a0, v36);
									v57 = fla((fp as u64).wrapping_add(22016), 80);
									cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v50, 80);
									cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v50, 80);
									v61 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v62 = bsl_r(v50, v61, v37);
									v63 = i13888049e247ea3d(cx, fp.wrapping_add(13312), v50, v54);
									v65 = clt_r(v38, v63);
									v66 = and_r(v50, v65);
									v67 = any(&v66);
									if v67 {
										v70 = i91876b0e3b8a5eaf(cx, fp.wrapping_add(13312), v66, splat64(a0 as u64), v54, v38);
										v72 = clt_r(v70, splat(v16 as u32));
										v73 = bic_r(v66, v72);
										v75 = bsl_r(v66, bsl_r(v73, splat(4294967295u32 as u32), v70), v39);
										v76 = orr_r(v40, v66);
										(v79, v80) = (v76, v75);
										break 'b14;
									} else {
										(v79, v80) = (v40, v39);
										break 'b14;
									}
								}
								v81 = bic_r(v50, v79);
								v83 = bsl_r(v81, sub_r(v38, v63), v38);
								v84 = bsl_r(v81, v62, v36);
								(v35, v36, v37, v38, v39, v40) = (v81, v84, v62, v83, v80, v79);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v27, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v30 = v44;
					break 'b3;
				}
			} else {
				v30 = v26;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2bd8a6116df59a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = i25373c793e61d841(cx, fp.wrapping_add(3072), v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2f28f0cf96bf0f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v178: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v180: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v181: R<1>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v199: R<1>;
	let mut v206: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v208: R<1>;
	let mut v315: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v285: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(37888), v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = i8e4bf5e36edc4fcb(cx, fp.wrapping_add(37888), v91, a0, v104, a2, a3, a4, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 376);
						v144 = fla((fp as u64).wrapping_add(23808), 376);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							ie6bed36d1c06fbc8(cx, fp.wrapping_add(37888), v28, a0, a5);
							v153 = fla((fp as u64).wrapping_add(55808), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v28, 376);
							break 'b22;
						} else {
							i94f50d20b0a459f9(cx, fp.wrapping_add(37888), v28, v145, a5);
							v157 = fla((fp as u64).wrapping_add(55808), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(55808), &v28, 376);
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23808), &v28, 376);
					v161 = fla((fp as u64).wrapping_add(12080), 376);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 376)) as *mut u8);
					v163 = fla((fp as u64).wrapping_add(12056), 376);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 376)) as *mut u8);
					v169 = fla((fp as u64).wrapping_add(12040), 376);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 376)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12048), 376);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 376)) as *mut u8);
					v173 = i05aaad8d29f16f2f(cx, fp.wrapping_add(37888), v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 1]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = i8e4bf5e36edc4fcb(cx, fp.wrapping_add(37888), v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
																	v252 = i8e4bf5e36edc4fcb(cx, fp.wrapping_add(37888), v236, a0, v244, a2, a5, v176, and_r(R(core::array::from_fn(|r| vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = i8e4bf5e36edc4fcb(cx, fp.wrapping_add(37888), v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 1]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = i8e4bf5e36edc4fcb(cx, fp.wrapping_add(37888), v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = i8e4bf5e36edc4fcb(cx, fp.wrapping_add(37888), v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = i05aaad8d29f16f2f(cx, fp.wrapping_add(37888), v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `merge_ixplaces_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3652688ca2926f5(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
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
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(56320), v6);
	v56 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(56320), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(56320), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v105 = fla((fp as u64).wrapping_add(19968), 216);
				v106 = fla((fp as u64).wrapping_add(26880), 216);
				i6a5ae260fc68c8cd(cx, fp.wrapping_add(56320), v102, v53, v67, v70, false);
				v108 = fla((fp as u64).wrapping_add(76288), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76288), &v102, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
				v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v113 = fla((fp as u64).wrapping_add(33792), 64);
				v114 = v67.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56320), v102, v53, v115);
				v117 = fla((fp as u64).wrapping_add(35840), 64);
				i111923976bd307b7(cx, fp.wrapping_add(56320), v102, v116, v112);
				v119 = fla((fp as u64).wrapping_add(59392), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59392), &v102, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v124 = (((v114 as u64)) as *const u32).read_unaligned();
				v125 = i3da52405010071fc(cx, fp.wrapping_add(56320), v102, v53, v124);
				v126 = fla((fp as u64).wrapping_add(38144), 104);
				v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i3da52405010071fc(cx, fp.wrapping_add(56320), v102, v53, v128);
				v130 = fla((fp as u64).wrapping_add(56320), 64);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v102, 64);
				v132 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
				v135 = fla((fp as u64).wrapping_add(41472), 104);
				i0205f81ee3628ea9(cx, fp.wrapping_add(56320), v102, splat64(v129 as u64), v105, v134);
				v137 = fla((fp as u64).wrapping_add(70144), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(70144), &v102, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
				v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v144 = fla((fp as u64).wrapping_add(44800), 20);
				i9f91e2edc4c5d6b8(cx, fp.wrapping_add(56320), v102, v105);
				v146 = fla((fp as u64).wrapping_add(66048), 20);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(66048), &v102, 20);
				v148 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
				v149 = fla((fp as u64).wrapping_add(45568), 20);
				i9f91e2edc4c5d6b8(cx, fp.wrapping_add(56320), v102, v105);
				cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(66048), &v102, 20);
				v153 = ld_u32(((fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v154 = add_r(v148, v153);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v102, 64);
				v156 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v158 = lda_u32_o(add64(v156, splat64(4u64 as u64)), v102);
				v161 = clt_r(v93, mul_r(v154, v158));
				v162 = and_r(v102, v161);
				v163 = any(&v162);
				if v163 {
					v166 = fla((fp as u64).wrapping_add(46336), 288);
					i933f40d76fd0a17c(cx, fp.wrapping_add(56320), v162, v105, splat64(v125 as u64));
					v168 = fla((fp as u64).wrapping_add(81408), 288);
					cpyb((fp as u64).wrapping_add(46336), (fp as u64).wrapping_add(81408), &v162, 288);
					v171 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v162);
					v173 = cne_r(v171, splat(0u32 as u32));
					v174 = bic_r(v162, v173);
					i47d29d7e16fc3ce3(cx, fp.wrapping_add(56320), v162, splat64(v125 as u64), v126, v166, bsl_r(v174, v141, v143), v93);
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

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib400b313f2da4297(cx: Cx) {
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
	i51c353e47f9f1015(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4049b8bc72ff7fd(cx: Cx) {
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
	if111658844a5f009(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib41e31d479943216(cx: Cx) {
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
	i6217764c66ff1d72(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib464c9f8a2251ee7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v29 = add64(a0, splat64(68u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = clt_r(a1, v30);
		v33 = bic_r(v2, v32);
		v34 = lda_u32(v29, v33);
		v35 = add64(a0, splat64(80u64 as u64));
		v36 = lda_u32(v35, v33);
		v39 = clt_r(a1, add_r(v34, v36));
		v40 = bic_r(v33, v39);
		v42 = bsl_r(v33, bsl_r(v40, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v43 = lda_u32(v29, v2);
		v45 = clt_r(a1, v43);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v29, v46);
			v50 = lda_u32(v35, v46);
			v53 = clt_r(a1, add_r(v49, v50));
			v54 = and_r(v46, v53);
			v55 = bic_r(v46, v53);
			v56 = lda_u32(v29, v54);
			v57 = sub_r(a1, v56);
			v58 = lda_u32(v29, v55);
			v59 = sub_r(a1, v58);
			v60 = lda_u32(v35, v55);
			v63 = bsl_r(v46, bsl_r(v55, sub_r(v59, v60), v57), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = add64(a0, splat64(72u64 as u64));
		v68 = lda_u32(v67, v2);
		v70 = ceq_r(v68, splat(2u32 as u32));
		v71 = bic_r(v2, v70);
		v73 = bsl_r(v71, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
		v74 = lda_u32(v67, v2);
		v76 = ceq_r(v74, splat(2u32 as u32));
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v76);
		v79 = any(&v77);
		if v79 {
			v82 = lda_u32(add64(a0, splat64(64u64 as u64)), v77);
			v83 = sub_r(v82, v73);
			v85 = clt_r(splat(4096u32 as u32), v83);
			v86 = bic_r(v77, v85);
			v87 = bsl_r(v86, v83, splat(4096u32 as u32));
			v90 = v87;
			break 'b6;
		} else {
			v90 = splat(v9 as u32);
			break 'b6;
		}
	}
	v92 = lda_u32(add64(a0, splat64(64u64 as u64)), v78);
	v93 = bsl_r(v78, v92, v90);
	v94 = R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-7))));
	v96 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v98 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v104 = add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(a1, v98), v94), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v105 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v42; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v66; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v73; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v93; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v104; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4a5e949599d2a96(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v24: R<1>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = lda_u64(add64(a0, splat64(280u64 as u64)), v29);
					v36 = (4u32.wrapping_mul(v17) as u64);
					v40 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(4608), v29, a1, a2, and_r((lo::<1, 2>(shr64(v34, (v36 as u32) % 64))), splat(15u32 as u32)));
					v41 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(4608), v29, a0, v17);
					v43 = ne64(v40, v41);
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, v41);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4d3e9afdf8298cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<2>;
	let mut v9: i64;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v1 = k;
		v46 = fla((fp as u64).wrapping_add(0), 4);
		v47 = (fp as u64).wrapping_add(0);
		v48 = a1.wrapping_sub(v47);
		v49 = add64(v46, splat64(v48 as u64));
		v9 = 0i64;
		v10 = i808413859d70b03d(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v11 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(v49, splat64(256u64 as u64));
				v19 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r))));
				v20 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r))));
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r))));
					v39 = i19f059ab17f0bfe6(cx, fp.wrapping_add(27648), v28, a0, add_r(v37, a2), splat(0u32 as u32));
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = i15f8c19732000914(cx, fp.wrapping_add(13824), v14, v19, v10, bsl_w(v29, splat64((0i64 as i64) as u64), v42));
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `key_ix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4eb0c8d3b0cfd39(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: u32;
	let mut v38: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: i32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	'b5: {
		v1 = k;
		v14 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v15 = cge_r(splat(a2 as u32), v14);
		v16 = v15;
		v17 = and_r(v1, v16);
		v18 = add64(a1, splat64(4u64 as u64));
		v19 = lda_u32(v18, v17);
		v22 = and_r(v15, clt_r(splat(a2 as u32), v19));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v27 = lda_u32(v18, v24);
				v29 = clt_r(splat(a2 as u32), v27);
				v30 = bic_r(v24, v29);
				v31 = lda_u32(v18, v30);
				v33 = bsl_r(v30, sub_r(splat(a2 as u32), v31), splat(a2 as u32));
				v35 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if v25 {
					if ((0u32 < v35)) {
						(v40, v41, v42, v43, v44) = (v24, 0u32, v33, splat(4294967295u32 as u32), v23);
						'l9: loop {
							v49 = (((base_on(&v40, (a0.wrapping_add(((64u32.wrapping_add(v41.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = lda_u32(v18, v40);
							v52 = clt_r(splat(a2 as u32), v50);
							v53 = bic_r(v40, v52);
							v55 = (((v49 == 8u32)) as i32);
							v60 = cne_r(bsl_r(v53, splat(((((((v49 & 1u32)) != 0u32)) as i32)) as u32), splat(v55 as u32)), R([vdupq_n_u32(0); 1]));
							v61 = v60;
							v62 = and_r(v40, v61);
							v64 = bsl_r(v62, sub_r(v42, splat(1u32 as u32)), v42);
							v67 = bsl_r(v62, ceq_r(v42, splat(0u32 as u32)), v60);
							v68 = and_r(v40, v67);
							v69 = bsl_r(v68, splat(v41 as u32), v43);
							v70 = orr_r(v44, v68);
							v71 = bic_r(v40, v70);
							v72 = any(&v71);
							if v72 {
								v84 = v41.wrapping_add(1u32);
								if v72 {
									if ((v84 < v35)) {
										(v40, v41, v42, v43, v44) = (v71, v84, v64, v69, v70);
										continue 'l9;
									} else {
										(v74, v75) = (v70, v69);
										break 'b8;
									}
								} else {
									(v74, v75) = (v70, v69);
									break 'b8;
								}
							} else {
								(v74, v75) = (v70, v69);
								break 'b8;
							}
						}
					} else {
						(v74, v75) = (v23, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v74, v75) = (v23, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v76 = bic_r(v24, v74);
			v77 = bsl_r(v76, splat(4294967295u32 as u32), v75);
			v38 = v77;
			break 'b5;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v38;
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib53988f4959f4f85(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: R<1>;
	let mut v123: u64;
	let mut v124: R<1>;
	let mut v130: u32;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v139: i64;
	let mut v142: i32;
	let mut v146: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = i3da52405010071fc(cx, fp.wrapping_add(19456), v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			i3b6bd7693e6af70d(cx, fp.wrapping_add(19456), v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			icea522d4621e4407(cx, fp.wrapping_add(19456), v97, v33);
			if v62 {
				'b20: {
					v112 = ie440002a6d747ae4(cx, fp.wrapping_add(21504), v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						icea522d4621e4407(cx, fp.wrapping_add(21504), v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					icea522d4621e4407(cx, fp.wrapping_add(19456), v97, v33);
					break 'b15;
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
	'b21: {
		v104 = (fp as u64).wrapping_add(10496);
		ie76b4a1d10f2772e(cx, fp.wrapping_add(19456), v6, a0, a1);
		v106 = (fp as u64).wrapping_add(36864);
		core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 248);
		i1e968453ba8a7285(cx, fp.wrapping_add(19456), v6, v33, v104, a3, a4, a5, a6);
		ibc55a8e3eb2f04d7(cx, fp.wrapping_add(19456), v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = iee31b92c2a1ed530(cx, fp.wrapping_add(19456), v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = i26f9a707f54db9a2(cx, fp.wrapping_add(19456), v97, a8, 1u32, v110, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned((words1(v124)[last(&v97)] as u32));
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v130 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v130 == 4294967295u32)) {
		return ;
	} else {
		v134 = iee31b92c2a1ed530(cx, fp.wrapping_add(19456), v6, v33, a1, v130, a4, a5, a6);
		if v98 {
			v136 = v91.wrapping_add(216u32);
			v139 = (((v136 & ((!0u32)))) as i64);
			v142 = (((a1.wrapping_add(((v136 as u64))) as u64)) as *const i32).read_unaligned();
			v146 = (v139.wrapping_add((((v142 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i29dc4b77cafe65ea(cx, fp.wrapping_add(19456), v97, a1, v146.wrapping_add(8u32.wrapping_mul(a3)), splat(v130 as u32), v110, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib553a954b8d9f8c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = ifd717be49adcad80(cx, fp.wrapping_add(1536), v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
						continue 'l1;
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
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5760cb5fc24e08d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i69bd3b69cdc380eb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

