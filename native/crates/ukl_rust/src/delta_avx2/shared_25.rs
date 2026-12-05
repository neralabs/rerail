//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5548ac331ca3d620(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v68: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v93: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v97: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a2)[first(&v2) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
				v29 = add_r(v28, splat(88u32 as u32));
				v32 = and_r(v29, splat(((!0u32)) as u32));
				v33 = lda_u64(a0, v2);
				v36 = lda_u32(add64(v33, cat_w(v29, R([vdupq_n_u32(0); 1]))), v2);
				v39 = add_r(v32, mul_r(v36, splat((1i64 as i32) as u32)));
				v41 = ceq_r(a1, splat(0u32 as u32));
				v42 = bic_r(v2, v41);
				v43 = any(&v42);
				if v43 {
					v50 = i0b48c3cd6c4f2574(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v42, a0, sub_r(a1, splat(1u32 as u32)));
					v51 = bsl_r(v42, v50, splat(0u32 as u32));
					v54 = v51;
					break 'b6;
				} else {
					v54 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v55 = i0b48c3cd6c4f2574(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
			v56 = fla((cx.fp as u64).wrapping_add(2304), 4);
			v58 = lda_u32(add64(a2, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v58, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v61, v62, v63, v64, v65) = (v2, splat(v10 as u32), v54, splat(if v15 { u32::MAX } else { 0 }), v6);
			'l7: loop {
				'b12: {
					v66 = any(&v61);
					if v66 {
						v75 = fla((cx.fp as u64).wrapping_add(2560), 4);
						v76 = ie091d2e89065df31(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a2, v56, v75);
						v77 = bsl_r(v61, v76, v62);
						v78 = cne_r(v76, splat(0u32 as u32));
						v81 = and_r(v78, cne_r(v77, splat(4294967295u32 as u32)));
						v82 = and_r(v61, v81);
						v83 = any(&v82);
						if v83 {
							(v88, v89, v90, v91, v92) = (v82, splat(0u32 as u32), v63, v64, v65);
							'l13: loop {
								'b18: {
									v93 = any(&v88);
									if v93 {
										v100 = clt_r(v89, v77);
										v101 = and_r(v88, v100);
										v102 = any(&v101);
										if v102 {
											v105 = cge_r(v90, v55);
											v106 = v105;
											v107 = bic_r(v101, v106);
											v108 = lda_u64(a0, v107);
											v112 = lda_u8(add64(v108, cat_w(add_r(v39, v90), R([vdupq_n_u32(0); 1]))), v107);
											v113 = v112;
											v114 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2560)) as *const u32).add(8 * r))));
											v120 = orr_r(v105, cne_r(v113, and_r(R(core::array::from_fn(|r| vshlq_u32(v114.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v89).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
											v121 = and_r(v101, v120);
											v122 = bsl_r(v121, splat(if false { u32::MAX } else { 0 }), v91);
											v123 = orr_r(v92, v121);
											v124 = bic_r(v101, v123);
											v125 = any(&v124);
											if v125 {
												v129 = bsl_r(v124, add_r(v89, splat(1u32 as u32)), v89);
												v131 = bsl_r(v124, add_r(v90, splat(1u32 as u32)), v90);
												(v88, v89, v90, v91, v92) = (v124, v129, v131, v122, v123);
												continue 'l13;
											} else {
												(v95, v96) = (v123, v122);
												break 'b18;
											}
										} else {
											(v95, v96) = (v92, v91);
											break 'b18;
										}
									} else {
										(v95, v96) = (v92, v91);
										break 'b18;
									}
								}
								v97 = bic_r(v82, v95);
								(v61, v62, v63, v64, v65) = (v97, v77, v90, v96, v95);
								continue 'l7;
							}
						} else {
							v68 = v77;
							break 'b12;
						}
					} else {
						v68 = v62;
						break 'b12;
					}
				}
				v69 = bic_r(v2, v65);
				v70 = ceq_r(v68, splat(0u32 as u32));
				v73 = bsl_r(v69, and_r(v70, ceq_r(v63, v55)), v64);
				v47 = v73;
				break 'b5;
			}
		} else {
			v45 = i926340324d3ceade(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, a1, v20);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5571d83a38f7d3c4(cx: Cx) {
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
	i37670b0f47845286(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5578bc796f4deacf(cx: Cx) {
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
	i71132d01c563b608(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55b6aa2dc969b859(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v42: R<1>;
	let mut v47: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, v11, v9);
			'l3: loop {
				'b7: {
					v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
					v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v37 == a1)) {
						v47 = if any(&v29) { v35 } else { v31 };
						v48 = orr_r(v32, v29);
						(v51, v52) = (v48, v47);
						break 'b7;
					} else {
						(v51, v52) = (v32, v31);
						break 'b7;
					}
				}
				v53 = bic_r(v29, v51);
				v54 = any(&v53);
				if v54 {
					v57 = if any(&v53) { v30.wrapping_add(1u32) } else { v30 };
					if v54 {
						if ((v57 < v26)) {
							(v29, v30, v31, v32) = (v53, v57, v52, v51);
							continue 'l3;
						} else {
							(v40, v41) = (v51, v52);
							break 'b4;
						}
					} else {
						(v40, v41) = (v51, v52);
						break 'b4;
					}
				} else {
					(v40, v41) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v40, v41) = (v9, v11);
			break 'b4;
		}
	}
	v42 = bic_r(v5, v40);
	return (if any(&v42) { 0u64 } else { v41 });
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55baa3ff6c76d645(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v46: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v63: u64;
	let mut v65: u32;
	let mut v66: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v16 as u64)) as *const u64).read_unaligned();
				v39 = (((v37.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v41 = (((v29 as u64)) as *const u64).read_unaligned();
				v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v39 > v43)) {
					v50 = v39;
					break 'b6;
				} else {
					v50 = v43;
					break 'b6;
				}
			}
			v51 = (cx.fp as u64).wrapping_add(25088);
			i6de2afb7bfa8fed5(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v10);
			v53 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
			v55 = (((v51 as u64)) as *const u32).read_unaligned();
			v56 = (cx.fp as u64).wrapping_add(32000);
			i6de2afb7bfa8fed5(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v10);
			core::ptr::copy((v53 as u64) as *const u8, (v56 as u64) as *mut u8, 216);
			v60 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v61 = v55.wrapping_add(v60);
			core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v63 = (((v29 as u64)) as *const u64).read_unaligned();
			v65 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v66 = v61.wrapping_mul(v65);
			if ((v50 > v66)) {
				v46 = v50;
				break 'b3;
			} else {
				v46 = v66;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55ced5f1ef805f8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v109: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v181: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v138: bool;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v190: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v133: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v333: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v176: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v228: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v357: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v274: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v261: R<1>;
	let mut v282: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v300: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	v6 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v28 = (l64(a0)[first(&v6) & 7] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v6, v30);
	v32 = (l64(a1)[first(&v6) & 7] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		'b6: {
			v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
			v41 = a1;
			v43 = sub64(v41, v40);
			v45 = lo::<1, 2>(({ let w0 = l64(v43); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
			v46 = add_r(v45, splat(40u32 as u32));
			v50 = lda_u32(add64(v40, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v51 = add_r(v45, splat(56u32 as u32));
			v55 = lda_u32(add64(v40, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v56 = add64(a0, splat64(336u64 as u64));
			v59 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v62 = lda_u32(add64(v40, cat_w(v46, R([vdupq_n_u32(0); 1]))), v6);
			sta_u32(v56, v6, (lo::<1, 2>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))))));
			v69 = cne_r(v55, splat(0u32 as u32));
			v70 = and_r(v6, v69);
			v71 = any(&v70);
			if v71 {
				v77 = cat_w(and_r(v51, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v80 = lda_u32(add64(v40, cat_w(v51, R([vdupq_n_u32(0); 1]))), v70);
				v84 = lo::<1, 2>(add64(v77, mul64(sx64(v80), splat64((8i64 as i64) as u64))));
				(v107, v108) = (v70, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v109 = any(&v107);
						if v109 {
							'b16: {
								v111 = clt_r(v108, v55);
								v112 = v111;
								v113 = and_r(v107, v112);
								v114 = any(&v113);
								if v114 {
									v121 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v113);
									v122 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v113, a0, 0u32);
									v124 = bsl_r(v113, lt64s(v121, v122), v111);
									v127 = v124;
									break 'b16;
								} else {
									v127 = v111;
									break 'b16;
								}
							}
							v128 = v127;
							v129 = and_r(v107, v128);
							v130 = any(&v129);
							if v130 {
								v133 = bsl_r(v129, add_r(v108, splat(1u32 as u32)), v108);
								(v107, v108) = (v129, v133);
								continue 'l5;
							} else {
								(v136, v137) = (v70, v108);
								break 'b13;
							}
						} else {
							(v136, v137) = (v70, v108);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v138 = any(&v136);
							if v138 {
								'b32: {
									v154 = clt_r(v137, v55);
									v155 = v154;
									v156 = and_r(v136, v155);
									v157 = any(&v156);
									if v157 {
										v164 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v137)), R([vdupq_n_u32(0); 1]))), v156);
										v165 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v156, a0, 0u32);
										v167 = bsl_r(v156, eq64(v164, v165), v154);
										v170 = v167;
										break 'b32;
									} else {
										v170 = v154;
										break 'b32;
									}
								}
								v171 = v170;
								v172 = and_r(v136, v171);
								v173 = any(&v172);
								if v173 {
									v176 = bsl_r(v172, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137) = (v172, v176);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v141 = cgt_r(v108, splat(0u32 as u32));
						v142 = bic_r(v70, v141);
						v146 = bsl_r(v70, mul_r(bsl_r(v142, splat(0u32 as u32), sub_r(v108, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
						v147 = mul_r(v137, splat(64u32 as u32));
						v149 = clt_r(v147, v50);
						v150 = bic_r(v70, v149);
						v152 = bsl_r(v70, bsl_r(v150, v50, v147), v50);
						(v87, v88) = (v152, v146);
						break 'b6;
					}
				}
			} else {
				(v87, v88) = (v50, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v90 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
			v91 = add_r(v45, splat(72u32 as u32));
			v95 = lda_u32(add64(v40, cat_w(add_r(v91, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v96 = cne_r(v95, splat(0u32 as u32));
			v97 = v96;
			v98 = and_r(v6, v97);
			v99 = add64(a0, splat64(300u64 as u64));
			v100 = lda_u32(v99, v98);
			v103 = and_r(v96, cge_r(v100, v90));
			v104 = and_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				(v185, v186, v187) = (v104, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v188 = any(&v185);
						if v188 {
							v205 = clt_r(v186, v90);
							v206 = and_r(v185, v205);
							v207 = any(&v206);
							if v207 {
								v210 = (words1(v186)[first(&v206) & 7] as u32);
								v211 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, a0, v210);
								v215 = bsl_w(v206, mul64(eor_r(v187, v211), splat64(15485907386658061715u64 as u64)), v187);
								if v207 {
									v219 = bsl_r(v206, add_r(v186, splat(1u32 as u32)), v186);
									(v185, v186, v187) = (v206, v219, v215);
									continue 'l14;
								} else {
									v190 = v215;
									break 'b30;
								}
							} else {
								v190 = v187;
								break 'b30;
							}
						} else {
							v190 = v187;
							break 'b30;
						}
					}
					v193 = cat_w(and_r(v91, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v196 = lda_u32(add64(v40, cat_w(v91, R([vdupq_n_u32(0); 1]))), v104);
					v200 = lo::<1, 2>(add64(v193, mul64(sx64(v196), splat64((1i64 as i64) as u64))));
					v202 = lo::<1, 2>(shr64(v190, (56u64 as u32) % 64));
					(v222, v223, v224, v225) = (v104, v88, v87, v9);
					'l35: loop {
						'b47: {
							v226 = any(&v222);
							if v226 {
								v231 = clt_r(v223, v87);
								v232 = and_r(v222, v231);
								v233 = any(&v232);
								if v233 {
									'b57: {
										v239 = lda_u8(add64(v40, cat_w(add_r(v200, v223), R([vdupq_n_u32(0); 1]))), v232);
										v241 = ceq_r(v239, v202);
										v242 = v241;
										v243 = and_r(v232, v242);
										v244 = any(&v243);
										if v244 {
											v247 = i837c8aece93dddba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v243, a0, v223, v90);
											v249 = bsl_r(v243, ceq_r(v247, splat((0i64 as i32) as u32)), v241);
											v252 = v249;
											break 'b57;
										} else {
											v252 = v241;
											break 'b57;
										}
									}
									v253 = v252;
									v254 = and_r(v232, v253);
									v255 = bsl_r(v254, v223, v224);
									v256 = orr_r(v225, v254);
									v257 = bic_r(v232, v256);
									v258 = any(&v257);
									if v258 {
										v261 = bsl_r(v257, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223, v224, v225) = (v257, v261, v255, v256);
										continue 'l35;
									} else {
										v228 = v255;
										break 'b47;
									}
								} else {
									v228 = v224;
									break 'b47;
								}
							} else {
								v228 = v224;
								break 'b47;
							}
						}
						if v105 {
							'b64: {
								v265 = clt_r(v228, v87);
								v266 = and_r(v104, v265);
								v267 = any(&v266);
								if v267 {
									v270 = add_r(v228, splat(1u32 as u32));
									v271 = bsl_r(v266, v270, v228);
									(v280, v281) = (v266, v271);
									'l63: loop {
										'b71: {
											v282 = any(&v280);
											if v282 {
												v284 = clt_r(v281, v87);
												v285 = v284;
												v286 = and_r(v280, v285);
												v290 = lda_u8(add64(v40, cat_w(add_r(v200, v281), R([vdupq_n_u32(0); 1]))), v286);
												v294 = and_r(v284, ceq_r(v290, v202));
												v295 = and_r(v280, v294);
												v296 = any(&v295);
												if v296 {
													v300 = bsl_r(v295, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281) = (v295, v300);
													continue 'l63;
												} else {
													(v303, v304) = (v266, v281);
													break 'b71;
												}
											} else {
												(v303, v304) = (v266, v281);
												break 'b71;
											}
										}
										'l71: loop {
											v305 = any(&v303);
											if v305 {
												'b76: {
													v307 = cgt_r(v304, v270);
													v308 = v307;
													v309 = and_r(v303, v308);
													v310 = any(&v309);
													if v310 {
														v314 = i837c8aece93dddba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v309, a0, sub_r(v304, splat(1u32 as u32)), v90);
														v316 = bsl_r(v309, cne_r(v314, splat((0i64 as i32) as u32)), v307);
														v319 = v316;
														break 'b76;
													} else {
														v319 = v307;
														break 'b76;
													}
												}
												v320 = v319;
												v321 = and_r(v303, v320);
												v322 = any(&v321);
												if v322 {
													v325 = bsl_r(v321, sub_r(v304, splat(1u32 as u32)), v304);
													(v303, v304) = (v321, v325);
													continue 'l71;
												} else {
													v274 = v304;
													break 'b64;
												}
											} else {
												v274 = v304;
												break 'b64;
											}
										}
									}
								} else {
									v274 = v228;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(324u64 as u64)), v104, v228);
							sta_u32(add64(a0, splat64(328u64 as u64)), v104, v274);
							v181 = v104;
							break 'b15;
						} else {
							v181 = v9;
							break 'b15;
						}
					}
				}
			} else {
				v181 = v9;
				break 'b15;
			}
		}
		v182 = bic_r(v6, v181);
		v183 = any(&v182);
		if v183 {
			(v330, v331, v332) = (v182, v88, v87);
			'l31: loop {
				'b44: {
					v333 = any(&v330);
					if v333 {
						v336 = clt_r(v331, v332);
						v337 = and_r(v330, v336);
						v338 = any(&v337);
						if v338 {
							v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
							v343 = lda_u32(v99, v337);
							v344 = i837c8aece93dddba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, a0, v342, v343);
							v346 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v347 = and_r(v337, v346);
							v348 = bic_r(v337, v346);
							v350 = bsl_r(v347, add_r(v342, splat(1u32 as u32)), v331);
							v351 = bsl_r(v348, v342, v332);
							v352 = bic_r(v337, v181);
							(v330, v331, v332) = (v352, v350, v351);
							continue 'l31;
						} else {
							(v355, v356) = (v182, v331);
							break 'b44;
						}
					} else {
						(v355, v356) = (v182, v331);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v357 = any(&v355);
						if v357 {
							'b60: {
								v364 = clt_r(v356, v50);
								v365 = v364;
								v366 = and_r(v355, v365);
								v367 = any(&v366);
								if v367 {
									v370 = lda_u32(v99, v366);
									v371 = i837c8aece93dddba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0, v356, v370);
									v373 = bsl_r(v366, ceq_r(v371, splat((0i64 as i32) as u32)), v364);
									v376 = v373;
									break 'b60;
								} else {
									v376 = v364;
									break 'b60;
								}
							}
							v377 = v376;
							v378 = and_r(v355, v377);
							v379 = any(&v378);
							if v379 {
								v382 = bsl_r(v378, add_r(v356, splat(1u32 as u32)), v356);
								v383 = bic_r(v378, v181);
								(v355, v356) = (v383, v382);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(324u64 as u64)), v182, v331);
					sta_u32(add64(a0, splat64(328u64 as u64)), v182, v356);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		ieacc241c05f67b30(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v28, v32);
		return ;
	}
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d14f44ebbc9e35(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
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

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5600ab288befa238(cx: Cx) {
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
	ic8adccfbb0735e04(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5636e89df9a7d55d(cx: Cx) {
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
	ie2a218b98d7c0402(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56546287f6dcba99(cx: Cx) {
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
	i449476bf66299695(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5679411093dedeba(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v26: u64;
	let mut v32: u64;
	let mut v30: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v50: R<1>;
	let mut v51: i64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v76: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: u64;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: u64;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v233: R<1>;
	let mut v129: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v130: u64;
	let mut v150: bool;
	let mut v137: u32;
	let mut v152: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v230: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v201: R<1>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	'b3: {
		v9 = k;
		v13 = 0u64;
		v15 = 0u32;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v26)) {
			v32 = a2;
			break 'b3;
		} else {
			v30 = (((a0 as u64)) as *const u64).read_unaligned();
			v32 = v30;
			break 'b3;
		}
	}
	if ((v32 == 0u64)) {
		return ;
	} else {
		v37 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v39 = v37;
		v41 = lo::<1, 2>(shr64(v39, (56u64 as u32) % 64));
		v43 = orr_r(shl64(v39, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v45, v46, v47) = (v9, v43, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v48 = any(&v45);
				if v48 {
					v63 = eq64(and_r(v46, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v64 = and_r(v45, v63);
					v65 = any(&v64);
					if v65 {
						v69 = bsl_w(v64, shl64(v46, (1u64 as u32) % 64), v46);
						v71 = bsl_r(v64, add_r(v47, splat(1u32 as u32)), v47);
						(v45, v46, v47) = (v64, v69, v71);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v50 = add_r(v47, splat(1u32 as u32));
			v51 = (v32 as i64);
			ife6c623e706fd671(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v37, v51.wrapping_neg());
			v54 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v54.wrapping_sub(v32));
			v57 = a0.wrapping_add(8u64);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			if ((v58 == 2u64)) {
				i9a0993fc7d77f0c4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
				return ;
			} else {
				v76 = (((v57 as u64)) as *const u64).read_unaligned();
				if ((v76 == 1u64)) {
					iccaa42c337303e52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
					return ;
				} else {
					v81 = (((v57 as u64)) as *const u64).read_unaligned();
					if ((v81 == 0u64)) {
						v84 = ia0a41ecb1aae32ea(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v51);
						v86 = ne64(v84, splat64((0i64 as i64) as u64));
						v87 = and_r(v9, v86);
						v88 = bic_r(v9, v87);
						v89 = any(&v88);
						if v89 {
							'b25: {
								if v89 {
									v129 = 0u32;
									'l24: loop {
										v130 = a0.wrapping_add(80u64);
										(((v130.wrapping_add(((v129 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v89 {
											v137 = v129.wrapping_add(1u32);
											if v89 {
												if ((v137 < 256u32)) {
													v129 = v137;
													continue 'l24;
												} else {
													(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
													break 'b25;
												}
											} else {
												(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
												break 'b25;
											}
										} else {
											(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
											break 'b25;
										}
									}
								} else {
									(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v150 = any(&v145);
								if v150 {
									v152 = cat_w(v146, R([vdupq_n_u32(0); 1]));
									v154 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v156 = lt64(v152, splat64(v154 as u64));
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										'b39: {
											v161 = a0.wrapping_add(1360u64);
											v164 = add64(splat64(v161 as u64), mul64(cat_w(v146, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											v166 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v157, v146), 16);
											v168 = ge64s(splat64((0i64 as i64) as u64), v166);
											v169 = and_r(v157, v168);
											v170 = bic_r(v157, v169);
											v171 = bic_r(v170, v87);
											v172 = any(&v171);
											if v172 {
												v176 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v171, v146), 16);
												v178 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v171, 0u64, 0u32, v176);
												v179 = bsl_w(v171, v178, v147);
												v181 = v179;
												v184 = bsl_r(v171, (lo::<1, 2>(shr64(v181, (56u64 as u32) % 64))), v148);
												v186 = orr_r(shl64(v181, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v195, v196, v197) = (v171, v186, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v198 = any(&v195);
														if v198 {
															v214 = eq64(and_r(v196, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v215 = and_r(v195, v214);
															v216 = any(&v215);
															if v216 {
																v220 = bsl_w(v215, shl64(v196, (1u64 as u32) % 64), v196);
																v222 = bsl_r(v215, add_r(v197, splat(1u32 as u32)), v197);
																(v195, v196, v197) = (v215, v220, v222);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v201 = bsl_r(v171, add_r(v197, splat(1u32 as u32)), v149);
													v202 = a0.wrapping_add(80u64);
													v204 = add64(splat64(v202 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
													v205 = ld_u8((0u64.wrapping_add((v202 as u64))) as *const u8, ix_on(v171, v184), 1);
													v208 = cgt_r(v201, v205);
													v209 = and_r(v171, v208);
													v210 = any(&v209);
													if v210 {
														{ let i = words1(v184); stj_u8(v209, and_r(v201, splat(0xff)), |j| ((0u64.wrapping_add((v202 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													} else {
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													}
												}
											} else {
												(v189, v190, v191) = (v147, v148, v149);
												break 'b39;
											}
										}
										v192 = bic_r(v157, v87);
										v193 = any(&v192);
										if v193 {
											v230 = bsl_r(v192, add_r(v146, splat(1u32 as u32)), v146);
											(v145, v146, v147, v148, v149) = (v192, v230, v189, v190, v191);
											continue 'l25;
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
						v91 = mul_r(v41, splat(32u32 as u32));
						v93 = clt_r(v50, splat(32u32 as u32));
						v94 = bic_r(v9, v93);
						v95 = bsl_r(v94, splat(32u32 as u32), v50);
						v97 = sub_r(add_r(v91, v95), splat(1u32 as u32));
						v98 = a0.wrapping_add(51536u64);
						v101 = add64(splat64(v98 as u64), mul64(cat_w(v97, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v102 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v103 = (v32 as u32);
						v105 = cgt_r(v102, splat(v103 as u32));
						v106 = and_r(v9, v105);
						v107 = bic_r(v9, v105);
						v108 = ld_u32(base_on(&v106, 0u64.wrapping_add((v98 as u64))), ix_on(v106, v97), 4);
						{ let i = words1(v97); stj_u32(v9, bsl_r(v107, splat(0u32 as u32), sub_r(v108, splat(v103 as u32))), |j| ((0u64.wrapping_add((v98 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v112 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = v113;
						v115 = and_r(v9, v114);
						v116 = a0.wrapping_add(80u64);
						v118 = add64(splat64(v116 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
						v119 = ld_u8(base_on(&v115, 0u64.wrapping_add((v116 as u64))), ix_on(v115, v41), 1);
						v123 = and_r(v113, cge_r(v95, v119));
						v124 = and_r(v9, v123);
						v125 = any(&v124);
						if v125 {
							v233 = i6d3f9cee8995952f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v124, a0, v41);
							{ let i = words1(v41); stj_u8(v124, v233, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56e5473754ab379c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = iaf3765ba3a2e2d20(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = id09835c91b14514b(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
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

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5708da897647a1a1(cx: Cx) {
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
	i16b900ecab1bd548(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i574da59f92de0c97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (((v14 as u64)) as *const u64).read_unaligned();
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v30 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v30 < v28)) {
			v35 = v28;
			break 'b3;
		} else {
			v35 = 0u32;
			break 'b3;
		}
	}
	return v35;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i576bb86f8c38a782(cx: Cx) {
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
	iad93b5eb72849d38(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i576bf3d90935a4ac(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: i64;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: i64;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v266: R<2>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 1])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = iaf3765ba3a2e2d20(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v74, a1, a4);
							v84 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 1])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(32u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = i8ed1bc36d7951d54(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 1])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(32u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i2133d375745aaae7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 1])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = ibc8d31c4dd922f63(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v145, a1, a4);
										v151 = ceq_r(v149, splat(4294967295u32 as u32));
										v152 = bic_r(v145, v151);
										v153 = ((-1i64 as i32) as i64);
										v156 = bsl_w(v145, bsl_w(v152, cat_w(v149, R([vdupq_n_u32(0); 1])), splat64(v153 as u64)), v136);
										v157 = orr_r(v135, v145);
										(v160, v161) = (v157, v156);
										break 'b25;
									} else {
										(v160, v161) = (v135, v136);
										break 'b25;
									}
								}
								v162 = bic_r(v137, v160);
								v163 = any(&v162);
								if v163 {
									'b30: {
										v166 = and_r(v140, v71);
										v167 = and_r(v162, v166);
										v168 = any(&v167);
										if v168 {
											v171 = iaf3765ba3a2e2d20(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v167, a1, a4);
											v180 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v171, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 1]))), v167);
											v182 = bsl_w(v167, cat_w(v180, R([vdupq_n_u32(0); 1])), v161);
											v183 = orr_r(v160, v167);
											(v186, v187) = (v183, v182);
											break 'b30;
										} else {
											(v186, v187) = (v160, v161);
											break 'b30;
										}
									}
									v188 = bic_r(v162, v186);
									v189 = any(&v188);
									if v189 {
										'b37: {
											v192 = and_r(v141, v96);
											v193 = and_r(v188, v192);
											v194 = any(&v193);
											if v194 {
												'b38: {
													v197 = ibc8d31c4dd922f63(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v193, a1, a4);
													v199 = ceq_r(v197, splat(4294967295u32 as u32));
													v200 = bic_r(v193, v199);
													v201 = ((-1i64 as i32) as i64);
													v202 = any(&v200);
													if v202 {
														v210 = i66e1c799c5615e2c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v200, a1, v197, a4);
														v211 = bsl_w(v200, v210, splat64(v201 as u64));
														v214 = v211;
														break 'b38;
													} else {
														v214 = splat64(v201 as u64);
														break 'b38;
													}
												}
												v215 = bsl_w(v193, v214, v187);
												v216 = orr_r(v186, v193);
												(v205, v206) = (v216, v215);
												break 'b37;
											} else {
												(v205, v206) = (v186, v187);
												break 'b37;
											}
										}
										v207 = bic_r(v188, v205);
										v208 = any(&v207);
										if v208 {
											'b43: {
												v220 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v221 = and_r(v207, v220);
												v222 = any(&v221);
												if v222 {
													v225 = lda_u64(v54, v221);
													v230 = lda_u32(add64(v225, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v221);
													v232 = bsl_w(v221, cat_w(v230, R([vdupq_n_u32(0); 1])), v206);
													v233 = orr_r(v205, v221);
													(v236, v237) = (v233, v232);
													break 'b43;
												} else {
													(v236, v237) = (v205, v206);
													break 'b43;
												}
											}
											v238 = bic_r(v207, v236);
											v239 = any(&v238);
											if v239 {
												'b50: {
													v243 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v244 = and_r(v238, v243);
													v245 = any(&v244);
													if v245 {
														v248 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words1(iota(0)); stj_u64(v244, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v250 = ibc75fdc1a89491e6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v244, a1, a4, v248);
														v251 = v250;
														v252 = and_r(v244, v251);
														v253 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v254 = bsl_w(v252, v253, v237);
														v255 = orr_r(v236, v252);
														v256 = bic_r(v244, v255);
														v257 = any(&v256);
														if v257 {
															v266 = lda_u64(v54, v256);
															v273 = lda_u32(add64(v266, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v256);
															v275 = bsl_w(v256, cat_w(v273, R([vdupq_n_u32(0); 1])), v254);
															v276 = orr_r(v255, v256);
															(v260, v261) = (v276, v275);
															break 'b50;
														} else {
															(v260, v261) = (v255, v254);
															break 'b50;
														}
													} else {
														(v260, v261) = (v236, v237);
														break 'b50;
													}
												}
												v262 = bic_r(v238, v260);
												v264 = bsl_w(v262, cat_w(a4, R([vdupq_n_u32(0); 1])), v261);
												v49 = v264;
												break 'b5;
											} else {
												v49 = v237;
												break 'b5;
											}
										} else {
											v49 = v206;
											break 'b5;
										}
									} else {
										v49 = v187;
										break 'b5;
									}
								} else {
									v49 = v161;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = iddd5ff39f21d0894(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30, v34, a2, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5793363637055136(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v143 = i5b81554629d2985e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57939b98958acea3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1) & 7] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 1]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i26b7ab70d0b49c8e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `digest_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i579a38ef839b18d2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = lda_u64(a0, v1);
				v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v1);
				v27 = ceq_r(a2, v25);
				v28 = and_r(v1, v27);
				v29 = any(&v28);
				if v29 {
					v35 = lda_u64(a1, v28);
					v37 = lda_u32(add64(a1, splat64(12u64 as u64)), v28);
					v45 = lda_u64(add64(v35, cat_w(add_r(v37, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v25, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v28);
					(v48, v49) = (v28, v45);
					break 'b6;
				} else {
					(v48, v49) = (v5, splat64(v10 as u64));
					break 'b6;
				}
			}
			v50 = bic_r(v1, v48);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(a1, v50);
				v55 = lda_u32(add64(a1, splat64(12u64 as u64)), v50);
				v61 = lda_u64(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v50);
				v62 = lda_u64(a1, v50);
				v64 = lda_u32(add64(a1, splat64(8u64 as u64)), v50);
				v69 = lda_u64(add64(v62, cat_w(add_r(v64, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v50);
				v71 = bsl_w(v50, add64(v61, v69), v49);
				v33 = v71;
				break 'b5;
			} else {
				v33 = v49;
				break 'b5;
			}
		} else {
			v31 = i1edfc97f64cb7746(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, a2);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i579f34afdc9e7edf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `wv_mode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57f2c6fcaae4f2f8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	'b3: {
		v6 = k;
		v29 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = lda_u32(add64(a0, cat_w(v34, R([vdupq_n_u32(0); 1]))), v6);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = ie6747053004d40aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = lda_u32(add64(a0, cat_w(v82, R([vdupq_n_u32(0); 1]))), v65);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = ie6747053004d40aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 1]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = lda_u32(add64(a0, cat_w(v83, R([vdupq_n_u32(0); 1]))), v120);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = ie6747053004d40aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 1]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5808e51a85005e23(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v143 = ie1d2fefb0ced210b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i585d45030827be3d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = i21eca8c32cfa15ca(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i588f181a77e6b6d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v143 = i536bd470a8eff99b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

