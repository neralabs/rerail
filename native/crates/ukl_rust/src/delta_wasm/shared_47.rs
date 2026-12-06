//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia55d2c77afc7ff1a(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i8592b9ae06072385(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia589339a9f24000a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = i94aa21e156adacf4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i5b1ae446bda286f5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = lda_u32(a5, v118);
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 2]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia58de4cc1e3cff74(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i9dda1e54b3f6eb78(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia5c703519c15213a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia5c840d99ec92a78(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (cx.fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (cx.fp as u64).wrapping_add(1024);
		v10 = i98946b3d38ded017(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i98946b3d38ded017(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia5d33289239fbf3f(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i358df9b863b8e22a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_anti_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia6674e944d5c4183(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			i6d8ecb049cb47705(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia67d5e21764bac62(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia6e930dc458f8b7d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia713065b44baa048(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v56: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v246: R<2>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: u64;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: R<2>;
	v13 = k;
	v56 = 0u64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v91), splat(3u32 as u32))));
			v136 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v110, v133), 1);
			v137 = (((v80 as u64)) as *const u32).read_unaligned();
			v140 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v141 = and_r(v110, v140);
			v142 = orr_r(v109, v141);
			v143 = bic_r(v110, v142);
			v144 = any(&v143);
			if v144 {
				v147 = v77.wrapping_add(20u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v149 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v63, v148);
				v150 = i0d44c202ff2ec7f0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v143, v124, v149, v127, v91, v137, 1u32);
				v152 = ceq_r(v150, splat(4294967295u32 as u32));
				v153 = and_r(v143, v152);
				v154 = orr_r(v142, v153);
				v155 = bic_r(v143, v154);
				v156 = any(&v155);
				if v156 {
					'b17: {
						v159 = (cx.fp as u64).wrapping_add(21248);
						v160 = v77.wrapping_add(24u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v161);
						v164 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v165 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v164);
						v167 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v171 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v172 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v171);
						v173 = (cx.fp as u64).wrapping_add(23040);
						i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v77, v162, v165, 8u32, v167, v169, v172);
						v175 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v175 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						core::ptr::copy((v173 as u64) as *const u8, (v159 as u64) as *mut u8, 56);
						v178 = if9575a5c5830a4eb(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v124, v127, v91, v137);
						v179 = v178;
						v180 = and_r(v155, v179);
						v181 = bic_r(v155, v179);
						v182 = any(&v180);
						if v182 {
							v186 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v187 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v63, v186);
							v190 = v187;
							break 'b17;
						} else {
							v190 = v56;
							break 'b17;
						}
					}
					'b20: {
						v191 = any(&v181);
						if v191 {
							v194 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v195 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v181, v63, v194);
							v196 = bsl_w(v181, splat64(v195 as u64), splat64(v190 as u64));
							v199 = v196;
							break 'b20;
						} else {
							v199 = splat64(v190 as u64);
							break 'b20;
						}
					}
					v200 = and_r(v136, splat(268435455u32 as u32));
					v201 = v77.wrapping_add(8u64);
					v202 = (((v201 as u64)) as *const u32).read_unaligned();
					v203 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v202);
					v204 = v77.wrapping_add(12u64);
					v205 = (((v204 as u64)) as *const u32).read_unaligned();
					v206 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v205);
					v207 = (((v147 as u64)) as *const u32).read_unaligned();
					v208 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v207);
					v209 = (((v160 as u64)) as *const u32).read_unaligned();
					v210 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v209);
					v211 = id4596546f123f588(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v124, v203, v206, v208, v210, v159, v127, v91, v150, 1u32);
					v212 = (((v201 as u64)) as *const u32).read_unaligned();
					v213 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v212);
					v214 = (((v204 as u64)) as *const u32).read_unaligned();
					v215 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v214);
					v216 = (((v147 as u64)) as *const u32).read_unaligned();
					v217 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v216);
					v218 = (((v160 as u64)) as *const u32).read_unaligned();
					v219 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v63, v218);
					v220 = ib9ac1de2fe82828f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v63 as u64), splat64(v124 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v159 as u64), splat64(v127 as u64), v91, v150, 1u32, v199, v200);
					v221 = add_r(v200, v220);
					(v223, v224) = (v155, v221);
					'l21: loop {
						'b26: {
							v225 = any(&v223);
							if v225 {
								v236 = clt_r(v224, add_r(v200, v211));
								v237 = and_r(v223, v236);
								v238 = any(&v237);
								if v238 {
									ic5025efb400a39d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v237, v199, v224);
									v242 = bic_r(v237, v154);
									v243 = any(&v242);
									if v243 {
										v246 = add_r(v224, splat(1u32 as u32));
										(v223, v224) = (v242, v246);
										continue 'l21;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						'b33: {
							v227 = ceq_r(v178, R([vdupq_n_u32(0); 2]));
							v229 = and_r(v227, cne_r(v220, splat(0u32 as u32)));
							v230 = v229;
							v231 = and_r(v155, v230);
							v232 = any(&v231);
							if v232 {
								v249 = (((v160 as u64)) as *const u32).read_unaligned();
								v250 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v231, v63, v249);
								v251 = v250.wrapping_add(328u64);
								v252 = { let a = [(v251 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v231); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v255 = clt_r(add_r(v252, v220), v252);
								v256 = and_r(v231, v255);
								v257 = any(&v256);
								if v257 {
									{ let b = bits(&v256); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v251.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v232 {
								v265 = ic5e03dee3924ecce(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v231, v124, v150);
								v266 = bsl_r(v231, v265, v229);
								v269 = v266;
								break 'b36;
							} else {
								v269 = v229;
								break 'b36;
							}
						}
						v270 = v269;
						v271 = and_r(v155, v270);
						v272 = any(&v271);
						if v272 {
							v274 = (((v160 as u64)) as *const u32).read_unaligned();
							v275 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v271, v63, v274);
							v276 = v275.wrapping_add(376u64);
							v277 = { let a = [(v276 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v280 = clt_r(add_r(v277, v220), v277);
							v281 = and_r(v271, v280);
							v282 = any(&v281);
							if v282 {
								{ let b = bits(&v281); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v276.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								return ;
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
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7b2feda2fefe4e4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: i64;
	let mut v19: i64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v21 = clt_r(a2, splat(64u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			v26 = v15.wrapping_add(1704u32);
			v28 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), a2));
			v31 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v22, v28), 1);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v23);
		if v35 {
			v37 = i48e7941b543776b4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, splat64(v17 as u64), splat64(v19 as u64), a2);
			v38 = bsl_r(v23, v37, v34);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v34;
			break 'b6;
		}
	}
	return v41;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7c4525a9ca5e7dc(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i666e570a01cdda66(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7c5ecb452126170(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `atoms_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7ec0eccd79eff23(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `probe_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia81b98534e28bbb9(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v46: u32;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v81: bool;
	let mut v72: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v114: i64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v96: u8;
	let mut v97: u32;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v127: R<4>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v111: u32;
	let mut v148: u32;
	let mut v144: R<4>;
	let mut v128: u32;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v163: u32;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v154: u32;
	let mut v157: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b7: {
					v34 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v38 = (((base_on(&v29, (v24.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v43 = (((base_on(&v29, (v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64))) as u64)) as u64)) as *const u64).read_unaligned();
					v46 = (((base_on(&v29, (v24.wrapping_add(((v34 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v48 = (((v46 & 16u32)) != 0u32);
					if v48 {
						v58 = (((base_on(&v29, (a0.wrapping_add(304u64) as u64)) as u64)) as *const u32).read_unaligned();
						v60 = bsl_r(v29, splat(if ((v38 == v58)) { u32::MAX } else { 0 }), splat(if v48 { u32::MAX } else { 0 }));
						v63 = v60;
						break 'b7;
					} else {
						v63 = splat(if v48 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v65 = and_r(v63, splat(if ((v43 != 0u64)) { u32::MAX } else { 0 }));
				(v67, v68, v69) = (v29, 0u32, v65);
				'l8: loop {
					'b13: {
						v70 = any(&v67);
						if v70 {
							'b14: {
								v81 = (v68 < v38);
								if v81 {
									v84 = bsl_r(v67, v69, splat(if v81 { u32::MAX } else { 0 }));
									v87 = v84;
									break 'b14;
								} else {
									v87 = splat(if v81 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v67, v88);
							v90 = any(&v89);
							if v90 {
								v96 = (((v24.wrapping_add(((v34.wrapping_add(8u32).wrapping_add(v68) as u64))) as u64)) as *const u8).read_unaligned();
								v97 = (v96 as u32);
								v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
								v106 = bsl_r(v89, splat(if ((v97 == ((((v99.wrapping_shr(((4u32.wrapping_mul(v68) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v69);
								v107 = bic_r(v89, v31);
								v108 = any(&v107);
								if v108 {
									v111 = v68.wrapping_add(1u32);
									(v67, v68, v69) = (v107, v111, v106);
									continue 'l8;
								} else {
									v72 = v106;
									break 'b13;
								}
							} else {
								v72 = v69;
								break 'b13;
							}
						} else {
							v72 = v69;
							break 'b13;
						}
					}
					'b21: {
						v73 = bic_r(v29, v31);
						v75 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
						v76 = and_r(v73, v75);
						v77 = bic_r(v73, v76);
						v78 = bic_r(v77, v31);
						v79 = any(&v78);
						if v79 {
							'b26: {
								v114 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, 0u32);
								v115 = a0.wrapping_add(304u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, v139);
													v142 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v138, ((v140 as u64)));
													if v79 {
														v154 = v139.wrapping_add(1u32);
														if v79 {
															v157 = (((v115 as u64)) as *const u32).read_unaligned();
															if ((v154 < v157)) {
																(v138, v139) = (v142, v154);
																continue 'l34;
															} else {
																v144 = v142;
																break 'b31;
															}
														} else {
															v144 = v142;
															break 'b31;
														}
													} else {
														v144 = v142;
														break 'b31;
													}
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b31;
											}
										} else {
											v144 = splat64(2611923443488327891u64 as u64);
											break 'b31;
										}
									}
									v145 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v144, 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v127);
							v131 = id8e60e5918a225eb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, v23, v128, v130);
							v133 = ceq_r(v131, splat(0u32 as u32));
							v134 = and_r(v78, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v32);
							v136 = orr_r(v31, v134);
							(v120, v121) = (v136, v135);
							break 'b21;
						} else {
							(v120, v121) = (v31, v32);
							break 'b21;
						}
					}
					v122 = bic_r(v29, v120);
					v123 = any(&v122);
					if v123 {
						v163 = v30.wrapping_add(1u32);
						if v123 {
							if ((v163 < v26)) {
								(v29, v30, v31, v32) = (v122, v163, v120, v121);
								continue 'l3;
							} else {
								(v50, v51) = (v120, v121);
								break 'b4;
							}
						} else {
							(v50, v51) = (v120, v121);
							break 'b4;
						}
					} else {
						(v50, v51) = (v120, v121);
						break 'b4;
					}
				}
			}
		} else {
			(v50, v51) = (v12, splat(if v22 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v52 = bic_r(v8, v50);
	return bsl_r(v52, splat(if true { u32::MAX } else { 0 }), v51);
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia82504eb3846cd3f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = ia7c5ecb452126170(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `rr_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia83ce4fe1829da8b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<4>;
	let mut v147: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v160: R<2>;
	'b5: {
		v5 = k;
		v25 = lda_u64(add64(a0, splat64(24u64 as u64)), v5);
		v26 = add64(a0, splat64(8u64 as u64));
		v27 = lda_u64(v26, v5);
		v28 = add64(a0, splat64(40u64 as u64));
		v29 = lda_u64(v26, v5);
		v30 = i35442d3e9788e8d6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v27, v28, v29, a1);
		v35 = lda_u32(add64(v25, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v30)), R([vdupq_n_u32(0); 2]))), v5);
		v38 = cne_r(and_r(v35, splat(65535u32 as u32)), splat(44u32 as u32));
		v39 = and_r(v5, v38);
		v40 = bic_r(v5, v39);
		v41 = any(&v40);
		if v41 {
			v43 = fla((cx.fp as u64).wrapping_add(4608), 24);
			zrob((cx.fp as u64).wrapping_add(4608), &v40, 24);
			v45 = lda_u64(a0, v40);
			{ let i = words2(iota(0)); stj_u64(v40, v45, |j| (((cx.fp as u64).wrapping_add(4608)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(4616), 24);
			v48 = lda_u64(v26, v40);
			v49 = lda_u64(v26, v40);
			v50 = id28831fd08c0a0dc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v40, v48, v28, v49, a1);
			{ let i = words2(iota(0)); stj_u32(v40, v50, |j| (((cx.fp as u64).wrapping_add(4616)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v52 = fla((cx.fp as u64).wrapping_add(4620), 24);
			v53 = lda_u64(v26, v40);
			v54 = lda_u64(v26, v40);
			v55 = i783c9e6182a2a272(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v40, v53, v28, v54, a1);
			{ let i = words2(iota(0)); stj_u32(v40, v55, |j| (((cx.fp as u64).wrapping_add(4620)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v57 = fla((cx.fp as u64).wrapping_add(4624), 24);
			{ let i = words2(iota(0)); stj_u8(v40, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(4624)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4608), &v40, 24);
			v61 = fla((cx.fp as u64).wrapping_add(1536), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v40, 24);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v66 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v69 = clt_r(v66, v68);
			v70 = v69;
			v71 = and_r(v40, v70);
			v73 = add64(v64, cat_w(v66, R([vdupq_n_u32(0); 2])));
			v74 = lda_u8(v73, v71);
			v77 = and_r(v69, ceq_r(v74, splat((45i64 as i32) as u32)));
			v78 = lda_u8(v73, v71);
			v80 = ceq_r(v78, splat((45i64 as i32) as u32));
			v81 = v80;
			v82 = bic_r(v71, v81);
			v83 = lda_u8(v73, v82);
			v88 = and_r(v69, orr_r(v80, ceq_r(v83, splat((43i64 as i32) as u32))));
			v89 = and_r(v40, v88);
			v91 = bsl_r(v89, add_r(v66, splat(1u32 as u32)), v66);
			v93 = ceq_r(v91, v68);
			v94 = and_r(v40, v93);
			v95 = orr_r(v39, v94);
			v96 = bic_r(v40, v95);
			v97 = any(&v96);
			if v97 {
				v102 = v77;
				v103 = bic_r(v96, v102);
				v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v107, v108, v109, v110, v111) = (v96, v91, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v95);
				'l6: loop {
					'b11: {
						v112 = any(&v107);
						if v112 {
							v121 = clt_r(v108, v68);
							v122 = and_r(v107, v121);
							v123 = any(&v122);
							if v123 {
								v128 = lda_u8(add64(v64, cat_w(v108, R([vdupq_n_u32(0); 2]))), v122);
								v130 = sub_r(v128, splat(48u32 as u32));
								v131 = cgt_r(v130, splat(9u32 as u32));
								v132 = v131;
								v133 = bic_r(v122, v132);
								v134 = cat_w(v130, R([vdupq_n_u32(0); 2]));
								v135 = sub64(v104, v134);
								v139 = orr_r(v131, lt64(({ let w0 = l64(v135); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
								v140 = and_r(v122, v139);
								v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v110);
								v142 = orr_r(v111, v140);
								v143 = bic_r(v122, v142);
								v146 = bsl_w(v143, add64(mul64(v109, splat64(10u64 as u64)), v134), v109);
								v147 = any(&v143);
								if v147 {
									v151 = bsl_r(v143, add_r(v108, splat(1u32 as u32)), v108);
									(v107, v108, v109, v110, v111) = (v143, v151, v146, v141, v142);
									continue 'l6;
								} else {
									(v114, v115, v116) = (v142, v146, v141);
									break 'b11;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b11;
							}
						} else {
							(v114, v115, v116) = (v111, v109, v110);
							break 'b11;
						}
					}
					v117 = bic_r(v96, v114);
					v118 = any(&v117);
					if v118 {
						v154 = bic_r(v117, v102);
						v156 = sub64(splat64(0u64 as u64), v115);
						sta_u64(a2, v117, bsl_w(v154, v115, v156));
						v160 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
						v100 = v160;
						break 'b5;
					} else {
						v100 = v116;
						break 'b5;
					}
				}
			} else {
				v100 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v100 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v100;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia87cd2ce7db7319e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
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
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v110 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v111 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i31bd9219138ce333(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v51, v65, v68, false);
			v113 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v98, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v98, 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v118 = v65.wrapping_add(4u64);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			v120 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v51, v119);
			v121 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v120, v117);
			v123 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v98, 64);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v130 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
			v131 = (((v118 as u64)) as *const u32).read_unaligned();
			v132 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v51, v131);
			v133 = (((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v98) as u64 * 64)) as *const u32).read_unaligned();
			i9ce7dcaa464905e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v110, v126, 12u32, v126, v133, v130, v117, v79);
			return ;
		} else {
			return ;
		}
	}
}

