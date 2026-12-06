//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ungiven_one`, called.
pub(super) unsafe fn iec74c508f12559f9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v86: R<2>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v100: i32;
	let mut v89: R<4>;
	let mut v109: u32;
	'b5: {
		v4 = k;
		v17 = ie59b0cf1bd576dfb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i3984f3698d8dc994(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, a0, a1, a2, v88);
										i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, a5, a6, v88, v89);
										if v54 {
											v109 = v88.wrapping_add(1u32);
											if v54 {
												if ((v109 < a4)) {
													v88 = v109;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v92 = ((-1i64 as i32) as u32);
						v94 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v95 = mul_r(splat(4u32 as u32), a6);
						v99 = add64(splat64(a5 as u64), add64(splat64(v94 as u64), cat_w(v95, R([vdupq_n_u32(0); 2]))));
						v100 = (v92 as i32);
						{ let i = words2(v95); stj_u32(v53, splat(v100 as u32), |j| ((0u64.wrapping_add((v94 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						i1f15a5c79e97ee4e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a5, a6, v100);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn iecafd72ee8d4959d(cx: Cx) {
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
	i22757274a83c594b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sort_items_n`, called.
pub(super) unsafe fn iecc2ee8221a26eab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (cx.fp as u64).wrapping_add(7424);
	v13 = (cx.fp as u64).wrapping_add(14336);
	i75ef08ba90d77e6a(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, true);
	v15 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v24);
	v26 = (cx.fp as u64).wrapping_add(23296);
	i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v25, v21);
	v28 = (cx.fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v31);
	v33 = i59adccc6d5db5772(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v35);
	v38 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = i31e00dad72c92800(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `state_first`, called.
#[inline(never)]
pub(super) unsafe fn ied1cfa233c6d4684(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(37120), 368);
	v8 = fla((cx.fp as u64).wrapping_add(48896), 368);
	ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
	v10 = fla((cx.fp as u64).wrapping_add(90624), 368);
	cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
	v13 = fla((cx.fp as u64).wrapping_add(37424), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(37400), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(37384), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(60928), 368);
	cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((cx.fp as u64).wrapping_add(18176), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v25 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v6);
	return v25;
}

/// `enc_put`, called.
pub(super) unsafe fn iedf1cd8658843748(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> bool {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: u32;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v102 = true;
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i46486d674486b062(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			if ((v99 == 4294967295u32)) {
				v102 = false;
				break 'b3;
			} else {
				i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, v99, v95, 8u32);
				i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v102 = true;
					break 'b3;
				} else {
					i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, v99.wrapping_add(8u32.wrapping_mul(v95)), v96, 8u32);
					i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v96, 1u32, a4, a5, a6, a7);
					v102 = true;
					break 'b3;
				}
			}
		}
	}
	return v102;
}

/// `rr_counted`, called.
pub(super) unsafe fn iee0a3cf812d1e341(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: bool;
	let mut v41: bool;
	'b3: {
		v0 = k;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(8u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = a0.wrapping_add(40u64);
		v17 = (((v14 as u64)) as *const u64).read_unaligned();
		v18 = i76b59c340849040b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v15, v16, v17, a1);
		v23 = (((v13.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (!((((v23 & 2147483648u32)) != 0u32)));
		if v26 {
			v28 = (((v12 as u64)) as *const u64).read_unaligned();
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v30 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = i76b59c340849040b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v29, v16, v30, a1);
			v36 = (((v28.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v31)) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = (((v36 & 65535u32)) < 51u32);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v26;
			break 'b3;
		}
	}
	return v41;
}

/// `wv_index`, called.
pub(super) unsafe fn iee115621f49d14c5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = i015438a6f8ded142(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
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
							v38 = i31d9c4e5d0a5e6a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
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
						v47 = lda_u64(v10, v34);
						v48 = lda_u64(v10, v34);
						v49 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v47, v12, v48, v17);
						v50 = lda_u64(v10, v34);
						v51 = lda_u64(v10, v34);
						v52 = i45fd508b403063f6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v50, v12, v51, a1);
						v54 = clt_r(v49, v52);
						v55 = bic_r(v34, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v49);
						(v16, v17, v18, v19) = (v34, v56, v33, v45);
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

/// `order_open`'s chunk of every lane.
pub(super) unsafe fn iee145468f92dbab9(cx: Cx) {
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
	ie175cbc5577bfb8b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rel_create`, called.
pub(super) unsafe fn iee298343ab04e2ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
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
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `order_passes_more`, called.
pub(super) unsafe fn iee2fc202d8f14684(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (cx.fp as u64).wrapping_add(12032);
		if337dcddb53ff2a8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v13 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 144);
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `names_of`, called.
pub(super) unsafe fn iee5f879c5de2ac29(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v14 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v15 = a0.wrapping_add(8u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v17 = a0.wrapping_add(40u64);
		v18 = (((v15 as u64)) as *const u64).read_unaligned();
		v19 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v1, v16, v17, v18, a1);
		v21 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v19));
		v24 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v1, v21), 1);
		v25 = and_r(v24, splat(65535u32 as u32));
		v26 = fla((cx.fp as u64).wrapping_add(768), 56);
		v27 = fla((cx.fp as u64).wrapping_add(6144), 24);
		zrob((cx.fp as u64).wrapping_add(6144), &v1, 24);
		v29 = (((a0 as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u64(v1, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla((cx.fp as u64).wrapping_add(6152), 24);
		v32 = (((v15 as u64)) as *const u64).read_unaligned();
		v33 = (((v15 as u64)) as *const u64).read_unaligned();
		v34 = i34d30b9adc805378(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v32, v17, v33, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v34, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6156), 24);
		v37 = (((v15 as u64)) as *const u64).read_unaligned();
		v38 = (((v15 as u64)) as *const u64).read_unaligned();
		v39 = ie2dd0d4180262535(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v37, v17, v38, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(6156)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(6160), 24);
		{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(6144), &v1, 24);
		v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v48 = fla((cx.fp as u64).wrapping_add(817), 56);
		v49 = ceq_r(v25, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v1, and_r(orr_r(v49, ceq_r(v25, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(816), 56);
		v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v55 = v54;
		v56 = bic_r(v1, v55);
		v57 = any(&v56);
		if v57 {
			'b6: {
				v59 = cge_r(v25, splat(51u32 as u32));
				v60 = v59;
				v61 = and_r(v56, v60);
				v62 = any(&v61);
				if v62 {
					v74 = i18c7ad1999d8540c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v61, splat64(a0 as u64), a1);
					v75 = bsl_r(v61, v74, v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = bsl_r(v56, v78, v54);
			v65 = v79;
			break 'b5;
		} else {
			v65 = v54;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v65, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(818), 56);
	v69 = if926985b1c393263(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, splat64(a0 as u64), a1, add64(v26, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v69, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v71 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `probe_may`, called.
pub(super) unsafe fn iee733fcf9debb4be(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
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
		v23 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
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
								v114 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, 0u32);
								v115 = a0.wrapping_add(304u64);
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								if ((v116 > 1u32)) {
									'b31: {
										if v79 {
											v148 = (((v115 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v148)) {
												(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
												'l34: loop {
													v140 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, a0, v139);
													v142 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v138, ((v140 as u64)));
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
									v145 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v144, 24301u64);
									v146 = v145;
									v127 = v146;
									break 'b26;
								} else {
									v127 = splat64(v114 as u64);
									break 'b26;
								}
							}
							v128 = (v43 as u32);
							v130 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, 0u64, 0u32, v127);
							v131 = if4b323701051786c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v78, v23, v128, v130);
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

/// `change_rows_change_items`'s chunk of every lane.
pub(super) unsafe fn iee780aa84eaa8765(cx: Cx) {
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
	i7657c09937f3605e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_clear_form`, called.
pub(super) unsafe fn iee7ee4e8d2d253e8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words2(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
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
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let i = words2(v57); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((v66 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `wv_rhead`, called.
pub(super) unsafe fn ieea01a38e864c8df(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v16 = (l64(a0)[first(&v0) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v12 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla((cx.fp as u64).wrapping_add(10752), 56);
					cpy(at((cx.fp as u64).wrapping_add(10752), iota(0), 56), l64(v54), &v51, 56);
					v57 = fla((cx.fp as u64).wrapping_add(10792), 56);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(10792)) as *const u8, iota(0), 56);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla((cx.fp as u64).wrapping_add(10796), 56);
					v63 = ld_u32(((cx.fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = i1675057d9341a8f1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = iad33990566bbc7c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `probe_of_words`, called.
pub(super) unsafe fn ief00b5c3a3ecc99e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v30: R<4>;
	let mut v49: u32;
	v0 = k;
	v10 = fla((cx.fp as u64).wrapping_add(6656), 368);
	v11 = fla((cx.fp as u64).wrapping_add(18432), 368);
	ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v13 = fla((cx.fp as u64).wrapping_add(60416), 368);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v17 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v18 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v25, v26, v27) = (v0, 0u32, v17);
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v34 = clt_r(splat(v26 as u32), a4);
				v35 = and_r(v25, v34);
				v36 = any(&v35);
				if v36 {
					v39 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v40 = (v26 as u64);
					v44 = orr_r(v27, splat64(v40.wrapping_shl(((4u32.wrapping_mul(v26) as u64)) as u32) as u64));
					{ let i = words2(iota(0)); stj_u64(v35, v44, |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v46 = bsl_w(v35, v44, v27);
					if v36 {
						v49 = v26.wrapping_add(1u32);
						(v25, v26, v27) = (v35, v49, v46);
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
		v30 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `ix_place_pass`, called.
pub(super) unsafe fn ief0768828aef9fef(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i40e116672191e62b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `plan_order_patterns_items`'s chunk of every lane.
pub(super) unsafe fn ief29a24249d17d6b(cx: Cx) {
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
	i4cd10ba839f6dd41(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_put`, called.
pub(super) unsafe fn ief540ceddeb6e2bf(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v72: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v86: R<2>;
	let mut v77: R<2>;
	let mut v84: R<2>;
	let mut v89: u32;
	v2 = k;
	v17 = (l64(a0)[first(&v2) & 7] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a2)[first(&v2) & 7] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add64(a0, splat64(324u64 as u64));
		v29 = lda_u32(v28, v2);
		v31 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v35 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a3), splat(0u32 as u32))));
		(v39, v40) = (v2, 0u32);
		'l3: loop {
			'b8: {
				v41 = any(&v39);
				if v41 {
					v64 = clt_r(splat(v40 as u32), v29);
					v65 = and_r(v39, v64);
					v66 = any(&v65);
					if v66 {
						'b13: {
							v72 = add64(a2, cat_w(add_r(v35, splat(4u32.wrapping_mul(v40) as u32)), R([vdupq_n_u32(0); 2])));
							if ((v40 == 3u32)) {
								v86 = splat(0u32 as u32);
								break 'b13;
							} else {
								v77 = lda_u32(v28, v65);
								v84 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, a1), splat(v40 as u32)))), R([vdupq_n_u32(0); 2]))), v65);
								v86 = v84;
								break 'b13;
							}
						}
						sta_u32(v72, v65, v86);
						if v66 {
							v89 = v40.wrapping_add(1u32);
							(v39, v40) = (v65, v89);
							continue 'l3;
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
			v45 = add64(a2, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v46 = lda_u32(v28, v2);
			v53 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			sta_u32(v45, v2, mul_r(v53, a4));
			v59 = cne_r(a5, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = any(&v60);
			if v61 {
				sta_u32(add64(a2, cat_w(add_r(v35, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 2]))), v60, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, v21, a3, a4, a5, a6);
		return ;
	}
}

/// `wave_map_write_items_inner`, called.
pub(super) unsafe fn ief6c32688ab6d372(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn ief7eb7a43a492a56(cx: Cx) {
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
	i00df87ff329735b0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_bloom_clear`, called.
pub(super) unsafe fn iefe128a39eca362f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = if605652097b714e1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 2]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `runs_same`, called.
pub(super) unsafe fn if014a7e22c91cd33(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `clif_f17_first_child`, called.
pub(super) unsafe fn if02dffda19a2c981(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = if780d15932b1a1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v11 = (v9.wrapping_shr(32u64 as u32) as u32);
		v13 = i72e85e5520d67178(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
		if ((v13 < 1u32)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		if ((v18 > 1u32)) {
			v21 = a3.wrapping_add(1u32);
			v24 = v21;
			break 'b6;
		} else {
			v24 = 4294967295u32;
			break 'b6;
		}
	}
	return v24;
}

/// `consolidate_header`'s chunk of every lane.
pub(super) unsafe fn if0505d65be823bb2(cx: Cx) {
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
	i059c3fcec0d64b51(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_reading`, called.
pub(super) unsafe fn if0575367f8e4bd29(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v94: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v34 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v21);
						v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v21);
						v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((cx.fp as u64).wrapping_add(12288), 80);
							cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((cx.fp as u64).wrapping_add(15360), 4);
							v65 = fla((cx.fp as u64).wrapping_add(15616), 4);
							v66 = ibf72a95408b5f5cc(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v59, v62, a2, v64, v65);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((cx.fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v78 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v79 = i0e2d97d8ca0633ea(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 2]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_items_inner`, called.
pub(super) unsafe fn if06494b9b39b789d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe fn if075ff5f62be028d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i183d383187db689b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_kf`, called.
pub(super) unsafe fn if090ee4e42f84352(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8112);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8116);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8120);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8124);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8128);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8132);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8136);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8140);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8144);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(14848);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `chains_place_items_inner`, called.
pub(super) unsafe fn if0b58611eb371171(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<4>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7680);
	v48 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v56, 176);
				v64 = (l64(v62)[first(&v56) & 7] as u64);
				v65 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v56, v64);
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
			if v57 {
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
										v115 = bsl_r(v56, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v56, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v56, v107);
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
							v130 = bic_r(v56, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v108, 176);
								v137 = (l64(v135)[first(&v108) & 7] as u64);
								v138 = i9dbc3be66eec5dc3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v137, v134);
								v141 = v138;
								break 'b25;
							} else {
								v141 = v41;
								break 'b25;
							}
						}
						v143 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v141 as u32)))[first(&v56) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, v85, a3, v143);
						if v57 {
							v146 = v78.wrapping_add(1u32);
							if v57 {
								if ((v146 < v44)) {
									v78 = v146;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_present`, called.
pub(super) unsafe fn if12791a5cb558db1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v166: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i161134e25f3b7cbb(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((cx.fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = id15f65088d3c9d86(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v98, a0, a1, a3, a5, a6, v83);
							{ let i = words2(iota(0)); stj_u64(v98, v106, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v86 = fla((cx.fp as u64).wrapping_add(9728), 128);
				v87 = i56b36a58ad5f8e5c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 2])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v176, v179), 4);
										v184 = if6d65bf4d697eda9(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v176, a0, v183);
										v186 = lda_u64(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 2])))), v176);
										v194 = bsl_r(v176, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn if143a5da96263676(cx: Cx) {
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
	ib288c8ec4be8553e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_wants`, called.
pub(super) unsafe fn if19b70b2cdd1e3f8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	'b3: {
		v1 = k;
		v11 = add64(a0, splat64(40u64 as u64));
		v12 = lda_u32(v11, v1);
		v14 = ceq_r(v12, splat(0u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u32(v11, v16);
			v21 = ceq_r(v19, splat(1u32 as u32));
			v22 = and_r(v16, v21);
			v23 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
			v24 = v23;
			v25 = bic_r(v22, v24);
			v26 = add64(a0, splat64(44u64 as u64));
			v27 = lda_u32(v26, v25);
			v29 = orr_r(v23, cne_r(v27, splat(1u32 as u32)));
			v32 = bsl_r(v22, orr_r(v29, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
			v33 = orr_r(v15, v22);
			v34 = bic_r(v16, v33);
			v35 = a2;
			v36 = and_r(v34, v35);
			v37 = lda_u32(v26, v36);
			v39 = and_r(a2, ceq_r(v37, splat(2u32 as u32)));
			v42 = bsl_r(v34, and_r(v39, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v32);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v45;
}

/// `item_digest`, called.
pub(super) unsafe fn if1aaee14d9d7b629(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v19: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v20: R<4>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = i2f3c6df3fbcee95b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, a1, splat(v15 as u32));
					v30 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		v20 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

