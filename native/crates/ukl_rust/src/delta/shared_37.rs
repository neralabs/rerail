//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `bloom_x`, called.
pub(super) unsafe fn i8e6a559207f60924(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i5c8a1bdd3ff808c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `i128_max`, called.
pub(super) unsafe fn i8e93ee3f396af2a4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a1, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = lda_u64(a1, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v7, v23);
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `anti_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i8e99cd109bcfd65c(cx: Cx) {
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
	i8d2784b1159ebac6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
pub(super) unsafe fn i8f04f6fd7a8904ad(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `state_live`, called.
#[inline(never)]
pub(super) unsafe fn i8f3728274f52c6b8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = if319c4e6e5c9bad3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i904bd2c21bffdc53(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, splat(a2 as u32));
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn i8f6db52f825029d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i84c980c7f91b344a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `text_hex`, called.
pub(super) unsafe fn i8fc7418562f9f219(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v95: R<2>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = ld_u8(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, a1), 1);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v40), 1);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 2]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<2, 4>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `pcol_whole`, called.
pub(super) unsafe fn i8fe8bc346a647765(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe fn i9040f5cea47ee05b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v100: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v168: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v275: bool;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v422: bool;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v308: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v399: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v436: bool;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v358: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v396: u32;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v1310: R<2>;
	let mut v1311: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v1315: R<2>;
	let mut v1321: R<2>;
	let mut v1327: R<2>;
	let mut v1333: R<2>;
	let mut v1339: R<2>;
	let mut v1345: R<2>;
	let mut v1351: R<2>;
	let mut v1357: R<2>;
	let mut v1361: R<2>;
	let mut v1363: R<2>;
	let mut v1364: R<2>;
	let mut v1367: R<2>;
	let mut v1368: R<2>;
	let mut v450: bool;
	let mut v453: R<2>;
	let mut v1369: R<2>;
	let mut v1370: bool;
	let mut v475: R<2>;
	let mut v473: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v1373: R<2>;
	let mut v1379: R<2>;
	let mut v1385: R<2>;
	let mut v1391: R<2>;
	let mut v1397: R<2>;
	let mut v1403: R<2>;
	let mut v1409: R<2>;
	let mut v1415: R<2>;
	let mut v1416: u32;
	let mut v1417: R<2>;
	let mut v1418: R<2>;
	let mut v1419: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v680: R<2>;
	let mut v1420: bool;
	let mut v481: bool;
	let mut v681: R<4>;
	let mut v682: R<4>;
	let mut v684: R<4>;
	let mut v685: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: bool;
	let mut v1429: R<2>;
	let mut v1430: R<2>;
	let mut v1431: bool;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1424: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v483: R<2>;
	let mut v694: R<4>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v1435: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: bool;
	let mut v1425: R<2>;
	let mut v1426: bool;
	let mut v496: u64;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v537: R<2>;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v1445: R<4>;
	let mut v1446: R<4>;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1450: R<2>;
	let mut v1452: R<2>;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1455: bool;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1539: R<2>;
	let mut v1543: R<2>;
	let mut v1545: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: u32;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v519: R<2>;
	let mut v540: bool;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v1464: R<4>;
	let mut v1465: R<2>;
	let mut v1467: R<2>;
	let mut v1468: R<2>;
	let mut v1469: R<2>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: R<2>;
	let mut v1475: R<2>;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1482: R<2>;
	let mut v1483: R<2>;
	let mut v1484: R<2>;
	let mut v1485: R<2>;
	let mut v1461: R<2>;
	let mut v1462: bool;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v542: R<2>;
	let mut v727: R<2>;
	let mut v730: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1489: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1496: R<2>;
	let mut v1497: R<2>;
	let mut v1498: bool;
	let mut v1534: u32;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: u32;
	let mut v559: u64;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v746: u32;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v1307: u32;
	let mut v1502: R<2>;
	let mut v1504: R<2>;
	let mut v1510: R<2>;
	let mut v1516: R<2>;
	let mut v1518: R<4>;
	let mut v1519: R<4>;
	let mut v1524: R<2>;
	let mut v1526: R<4>;
	let mut v1527: R<4>;
	let mut v570: u32;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v752: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v592: R<4>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v768: R<4>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: bool;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v606: u32;
	let mut v607: R<2>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v608: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v610: bool;
	let mut v805: R<4>;
	let mut v806: R<2>;
	let mut v808: R<2>;
	let mut v811: R<2>;
	let mut v820: u32;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v843: R<2>;
	let mut v844: u32;
	let mut v845: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v846: bool;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v867: bool;
	let mut v848: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v647: R<4>;
	let mut v871: R<2>;
	let mut v874: R<2>;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v938: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v670: R<2>;
	let mut v648: R<4>;
	let mut v653: R<2>;
	let mut v655: R<2>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v952: R<2>;
	let mut v982: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v671: R<4>;
	let mut v673: u32;
	let mut v883: u64;
	let mut v884: u32;
	let mut v886: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v972: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v964: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v889: u32;
	let mut v892: R<2>;
	let mut v895: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v979: R<2>;
	let mut v973: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1052: R<2>;
	let mut v1053: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1060: R<2>;
	let mut v1063: R<2>;
	let mut v999: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<4>;
	let mut v1012: R<2>;
	let mut v1018: R<2>;
	let mut v1020: R<4>;
	let mut v1022: R<2>;
	let mut v1028: R<2>;
	let mut v1030: R<4>;
	let mut v1031: R<4>;
	let mut v1036: R<2>;
	let mut v1038: R<4>;
	let mut v1043: R<2>;
	let mut v1162: R<2>;
	let mut v1163: u32;
	let mut v1164: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v980: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1067: bool;
	let mut v1165: bool;
	let mut v902: u32;
	let mut v1069: R<4>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: bool;
	let mut v1078: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1186: bool;
	let mut v1167: R<2>;
	let mut v1085: R<4>;
	let mut v1086: R<4>;
	let mut v1087: R<2>;
	let mut v1089: R<2>;
	let mut v1092: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: bool;
	let mut v1189: R<4>;
	let mut v1191: R<2>;
	let mut v1192: R<4>;
	let mut v1193: R<4>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1197: R<2>;
	let mut v1199: R<2>;
	let mut v1201: R<4>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: bool;
	let mut v1170: R<2>;
	let mut v1177: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: bool;
	let mut v1144: R<2>;
	let mut v1147: R<2>;
	let mut v1209: R<4>;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1220: R<2>;
	let mut v1222: R<4>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1225: bool;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1097: R<4>;
	let mut v1098: R<4>;
	let mut v1099: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1270: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v1274: bool;
	let mut v1230: R<2>;
	let mut v1232: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1239: R<2>;
	let mut v1243: R<2>;
	let mut v1249: R<2>;
	let mut v1251: R<4>;
	let mut v1252: R<4>;
	let mut v1257: R<2>;
	let mut v1259: R<4>;
	let mut v1260: R<4>;
	let mut v1265: R<2>;
	let mut v1266: bool;
	let mut v1108: R<2>;
	let mut v1111: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<2>;
	let mut v1117: bool;
	let mut v1278: R<2>;
	let mut v1281: R<2>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1284: bool;
	let mut v1304: u32;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1135: R<2>;
	let mut v1138: R<2>;
	let mut v1287: R<2>;
	let mut v1290: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1291: bool;
	let mut v1294: R<2>;
	let mut v1295: R<2>;
	let mut v1298: R<2>;
	let mut v1301: R<2>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = iac44db21dde5e404(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = i4d480f799d07f156(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = i47ea1d40516c4a2c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words2(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							v139 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v140 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
							v141 = bsl_w(v135, v140, v93);
							v142 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v143 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
							v144 = bsl_w(v135, v143, v94);
							v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
							v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v147 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
							v148 = i6753e0c10e1df71f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, splat64(a1 as u64), v147);
							v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
							v151 = and_r(v135, v150);
							v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
							v154 = cgt_r(a3, splat(0u32 as u32));
							v157 = and_r(v154, ceq_r(v153, a3));
							v158 = and_r(v151, v157);
							v159 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v160 = bsl_r(v158, v159, v97);
							v161 = bsl_r(v158, v98, v99);
							v163 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v164 = bic_r(v135, v68);
							v165 = any(&v164);
							if v165 {
								v168 = i36be244e1c77d776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v164, a0, v72, v73, v145, v141, v144);
								{ let i = words2(iota(0)); stj_u32(v164, v168, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v164, v141, v144, v145, v153, v160, v163, v161);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v161, v163, v160);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b14: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
					v109 = and_r(v106, ceq_r(a3, add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i42e799a6fa7da395(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v112); stj_u32(v69, (lo::<2, 4>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v117); stj_u32(v69, (lo::<2, 4>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = lo::<2, 4>(v74);
					{ let i = words2(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 2])));
					if ((v64 == 4294967295u32)) {
						v174 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v70 {
							v221 = ied1cfa233c6d4684(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v223 = ceq_r(v221, splat(4294967295u32 as u32));
							v224 = bic_r(v69, v223);
							v225 = any(&v224);
							if v225 {
								v228 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v224, a0, v64, v221, 1u32);
								v230 = bsl_r(v224, (lo::<2, 4>(v228)), splat(4294967295u32 as u32));
								v174 = v230;
								break 'b14;
							} else {
								v174 = splat(4294967295u32 as u32);
								break 'b14;
							}
						} else {
							v174 = splat(v37 as u32);
							break 'b14;
						}
					}
				}
				'b22: {
					{ let i = words2(v127); stj_u32(v69, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v176 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v176); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(20u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
					v183 = v75;
					v184 = bic_r(v69, v183);
					v185 = v109;
					v186 = bic_r(v184, v185);
					{ let i = words2(v180); stj_u32(v69, bsl_r(v184, bsl_r(v186, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v190 = add_r(a4, splat(24u32 as u32));
					v192 = add64(splat64(a1 as u64), cat_w(v190, R([vdupq_n_u32(0); 2])));
					v193 = bic_r(v69, v185);
					{ let i = words2(v190); stj_u32(v69, add_r(v104, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v197 = add_r(a4, splat(28u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v197); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v201); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v205); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v209); stj_u32(v69, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v213); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v218 = and_r(v69, v185);
					v219 = any(&v218);
					if v219 {
						v233 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v233); stj_u32(v218, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v237 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v237); stj_u32(v218, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v241); stj_u32(v218, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v245); stj_u32(v218, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v249); stj_u32(v218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v253); stj_u32(v218, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v257); stj_u32(v218, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v270, v271, v272, v273, v274) = (v218, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l21: loop {
							'b29: {
								v275 = any(&v270);
								if v275 {
									v284 = clt_r(splat(v271 as u32), v111);
									v285 = and_r(v270, v284);
									v286 = any(&v285);
									if v286 {
										'b39: {
											v290 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v285, a0, v72, v73, v110, v110, ((v271 as i64)));
											v292 = ceq_r(v290, splat(4294967295u32 as u32));
											v293 = and_r(v285, v292);
											v294 = bsl_r(v293, splat(8u32 as u32), v272);
											v295 = orr_r(v273, v293);
											v296 = bic_r(v285, v295);
											v297 = any(&v296);
											if v297 {
												'b45: {
													v300 = cat_w(v290, R([vdupq_n_u32(0); 2]));
													v301 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v302 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v296, splat64(a0 as u64), v72, v300, v301);
													v304 = 20u32.wrapping_add(4u32.wrapping_mul(v271));
													v305 = 4u32.wrapping_mul(v304);
													v306 = add_r(a4, splat(v305 as u32));
													v308 = add64(splat64(a1 as u64), cat_w(v306, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v311 = ceq_r(v302, splat(1u32 as u32));
													v312 = and_r(v296, v311);
													v313 = bic_r(v296, v311);
													v314 = any(&v312);
													if v314 {
														v323 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v324 = i5c04c2a5b4cbcde2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v312, a1, a4, v304, v323);
														v326 = cne_r(v324, splat(4294967295u32 as u32));
														v327 = and_r(v312, v326);
														v328 = bic_r(v312, v326);
														v329 = bsl_r(v327, splat(3u32 as u32), v302);
														v332 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v324, splat(1u32 as u32))));
														v335 = ld_u32(base_on(&v327, 0u64.wrapping_add((a1 as u64))), ix_on(v327, v332), 1);
														v336 = bsl_r(v327, v335, splat(0u32 as u32));
														v337 = any(&v328);
														if v337 {
															v358 = bsl_r(v328, splat(((65024u32 | v271.wrapping_shl(16u32 as u32))) as u32), v336);
															(v340, v341) = (v329, v358);
															break 'b45;
														} else {
															(v340, v341) = (v329, v336);
															break 'b45;
														}
													} else {
														(v340, v341) = (v302, splat(0u32 as u32));
														break 'b45;
													}
												}
												v343 = ceq_r(v340, splat(6u32 as u32));
												v344 = and_r(v313, v343);
												v345 = bic_r(v313, v343);
												v346 = bsl_r(v344, splat(6u32 as u32), v294);
												v347 = orr_r(v295, v344);
												v349 = ceq_r(v340, splat(0u32 as u32));
												v350 = and_r(v345, v349);
												v351 = bsl_r(v350, splat(8u32 as u32), v346);
												v352 = orr_r(v347, v350);
												v353 = bic_r(v296, v352);
												v354 = any(&v353);
												if v354 {
													v361 = ceq_r(v340, splat(4u32 as u32));
													v364 = orr_r(v361, ceq_r(v340, splat(5u32 as u32)));
													v365 = and_r(v353, v364);
													v368 = bsl_r(v365, orr_r(v274, splat(1u32.wrapping_shl(v271 as u32) as u32)), v274);
													{ let i = words2(v306); stj_u32(v353, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v371 = 4u32.wrapping_mul(v304.wrapping_add(1u32));
													v372 = add_r(a4, splat(v371 as u32));
													{ let i = words2(v372); stj_u32(v353, v341, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v304.wrapping_add(2u32));
													v378 = add_r(a4, splat(v377 as u32));
													v380 = add64(splat64(a1 as u64), cat_w(v378, R([vdupq_n_u32(0); 2])));
													v381 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v378); stj_u32(v353, (lo::<2, 4>(v381)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v385 = 4u32.wrapping_mul(v304.wrapping_add(3u32));
													v386 = add_r(a4, splat(v385 as u32));
													v388 = add64(splat64(a1 as u64), cat_w(v386, R([vdupq_n_u32(0); 2])));
													v389 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v386); stj_u32(v353, (lo::<2, 4>(shr64(v389, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v317, v318, v319) = (v352, v351, v368);
													break 'b39;
												} else {
													(v317, v318, v319) = (v352, v351, v274);
													break 'b39;
												}
											} else {
												(v317, v318, v319) = (v295, v294, v274);
												break 'b39;
											}
										}
										v320 = bic_r(v285, v317);
										v321 = any(&v320);
										if v321 {
											v396 = v271.wrapping_add(1u32);
											(v270, v271, v272, v273, v274) = (v320, v396, v318, v317, v319);
											continue 'l21;
										} else {
											(v277, v278, v279) = (v317, v319, v318);
											break 'b29;
										}
									} else {
										(v277, v278, v279) = (v273, v274, v272);
										break 'b29;
									}
								} else {
									(v277, v278, v279) = (v273, v274, v272);
									break 'b29;
								}
							}
							v280 = bic_r(v218, v277);
							v281 = any(&v280);
							if v281 {
								v399 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v399); stj_u32(v280, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v406 = bsl_r(v280, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words2(iota(0)); stj_u32(v280, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v408 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v263, v264, v265, v266) = (v277, v406, v279, v408);
								break 'b22;
							} else {
								(v263, v264, v265, v266) = (v277, splat(12u32 as u32), v279, splat(if true { u32::MAX } else { 0 }));
								break 'b22;
							}
						}
					} else {
						(v263, v264, v265, v266) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b22;
					}
				}
				v267 = bic_r(v69, v263);
				v268 = any(&v267);
				if v268 {
					(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v267, 0u32, splat64(0u64 as u64), v264, v263, v265, splat(v37 as u32), splat(v37 as u32), v266);
					'l30: loop {
						'b42: {
							v422 = any(&v413);
							if v422 {
								v431 = clt_r(splat(v414 as u32), v104);
								v432 = and_r(v413, v431);
								v433 = any(&v432);
								if v433 {
									'b54: {
										v436 = (v414 == 0u32);
										if v436 {
											v440 = bsl_r(v432, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
											v443 = v440;
											break 'b54;
										} else {
											v443 = splat(if v436 { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									'b62: {
										v444 = v443;
										v445 = and_r(v432, v444);
										v446 = bic_r(v432, v444);
										v447 = bsl_r(v445, v103, splat(4294967295u32 as u32));
										v448 = any(&v446);
										if v448 {
											'b65: {
												v450 = (v414 > 0u32);
												if v450 {
													v475 = splat(if v450 { u32::MAX } else { 0 });
													break 'b65;
												} else {
													v473 = bsl_r(v446, cne_r(v105, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
													v475 = v473;
													break 'b65;
												}
											}
											v476 = orr_r(v475, v109);
											(v478, v479, v480) = (v446, 0u32, v447);
											'l69: loop {
												'b82: {
													v481 = any(&v478);
													if v481 {
														v487 = clt_r(splat(v479 as u32), v104);
														v491 = and_r(and_r(v487, ceq_r(v480, splat(4294967295u32 as u32))), v476);
														v492 = and_r(v478, v491);
														v493 = any(&v492);
														if v493 {
															'b98: {
																v496 = (v479 as u64);
																v499 = eq64(and_r(shr64(v415, (v496 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v500 = v499;
																v501 = and_r(v492, v500);
																v502 = any(&v501);
																if v502 {
																	'b107: {
																		v505 = cne_r(a7, splat(4294967295u32 as u32));
																		v508 = and_r(v505, splat(if ((v479 < 64u32)) { u32::MAX } else { 0 }));
																		v509 = and_r(v501, v508);
																		v510 = bic_r(v501, v508);
																		v511 = 4u32.wrapping_mul(v479);
																		v512 = add_r(a7, splat(v511 as u32));
																		v515 = ld_u32(base_on(&v509, 0u64.wrapping_add((a5 as u64))), ix_on(v509, v512), 1);
																		v516 = any(&v510);
																		if v516 {
																			v526 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v510, a0, v72, v73, splat(v479 as u32));
																			v527 = bsl_r(v510, v526, v515);
																			v530 = v527;
																			break 'b107;
																		} else {
																			v530 = v515;
																			break 'b107;
																		}
																	}
																	v531 = i26d3767df5f8df22(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v501, a0, a1, a4, v416, v72, v73, v530, v75, v109, v74);
																	v532 = bsl_r(v501, v531, v499);
																	v519 = v532;
																	break 'b98;
																} else {
																	v519 = v499;
																	break 'b98;
																}
															}
															v520 = v519;
															v521 = and_r(v492, v520);
															v522 = bsl_r(v521, splat(v479 as u32), v480);
															v523 = bic_r(v492, v417);
															v524 = any(&v523);
															if v524 {
																v534 = v479.wrapping_add(1u32);
																(v478, v479, v480) = (v523, v534, v522);
																continue 'l69;
															} else {
																v483 = v522;
																break 'b82;
															}
														} else {
															v483 = v480;
															break 'b82;
														}
													} else {
														v483 = v480;
														break 'b82;
													}
												}
												v484 = bic_r(v446, v417);
												v485 = cne_r(v483, splat(4294967295u32 as u32));
												(v537, v538, v539) = (v484, 0u32, v483);
												'l90: loop {
													'b112: {
														v540 = any(&v537);
														if v540 {
															v551 = clt_r(splat(v538 as u32), v104);
															v554 = and_r(v551, ceq_r(v539, splat(4294967295u32 as u32)));
															v555 = and_r(v537, v554);
															v556 = any(&v555);
															if v556 {
																v559 = (v538 as u64);
																v563 = eq64(and_r(shr64(v415, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v564 = and_r(v555, v563);
																v565 = bsl_r(v564, splat(v538 as u32), v539);
																v566 = bic_r(v555, v417);
																v567 = any(&v566);
																if v567 {
																	v570 = v538.wrapping_add(1u32);
																	(v537, v538, v539) = (v566, v570, v565);
																	continue 'l90;
																} else {
																	v542 = v565;
																	break 'b112;
																}
															} else {
																v542 = v539;
																break 'b112;
															}
														} else {
															v542 = v539;
															break 'b112;
														}
													}
													v544 = and_r(cne_r(v542, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v547 = and_r(v544, ceq_r(v485, R([vdupq_n_u32(0); 2])));
													v548 = and_r(v484, v547);
													v549 = any(&v548);
													if v549 {
														'b127: {
															v573 = cne_r(a7, splat(4294967295u32 as u32));
															v576 = and_r(v573, clt_r(v542, splat(64u32 as u32)));
															v577 = and_r(v548, v576);
															v578 = bic_r(v548, v576);
															v580 = add_r(a7, mul_r(splat(4u32 as u32), v542));
															v583 = ld_u32(base_on(&v577, 0u64.wrapping_add((a5 as u64))), ix_on(v577, v580), 1);
															v584 = any(&v578);
															if v584 {
																v587 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v578, a0, v72, v73, v542);
																v588 = bsl_r(v578, v587, v583);
																v591 = v588;
																break 'b127;
															} else {
																v591 = v583;
																break 'b127;
															}
														}
														v592 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v548, a0, v62, v591, 4u32);
														v593 = ne64(v592, splat64(v78 as u64));
														v595 = and_r(v593, ne64(v592, splat64(v81 as u64)));
														v598 = and_r(v595, ne64(v592, splat64(v84 as u64)));
														v599 = and_r(v548, v598);
														v600 = any(&v599);
														if v600 {
															v602 = bsl_r(v599, splat(4294967295u32 as u32), v542);
															(v605, v606, v607) = (v599, 0u32, v602);
															'l137: loop {
																v608 = any(&v605);
																if v608 {
																	'b155: {
																		v610 = (v606 < 64u32);
																		if v610 {
																			v614 = bsl_r(v605, ceq_r(v607, splat(4294967295u32 as u32)), splat(if v610 { u32::MAX } else { 0 }));
																			v617 = v614;
																			break 'b155;
																		} else {
																			v617 = splat(if v610 { u32::MAX } else { 0 });
																			break 'b155;
																		}
																	}
																	v618 = v617;
																	v619 = and_r(v605, v618);
																	v620 = any(&v619);
																	if v620 {
																		'b174: {
																			v622 = add_r(a6, splat(v606 as u32));
																			v625 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v619, v622), 1);
																			v626 = v625;
																			v627 = clt_r(v626, v104);
																			v628 = v627;
																			v629 = and_r(v619, v628);
																			v630 = bic_r(v619, v628);
																			v631 = any(&v629);
																			if v631 {
																				'b180: {
																					v636 = and_r(v573, clt_r(v626, splat(64u32 as u32)));
																					v637 = and_r(v629, v636);
																					v638 = bic_r(v629, v636);
																					v640 = add_r(a7, mul_r(splat(4u32 as u32), v626));
																					v643 = ld_u32(base_on(&v637, 0u64.wrapping_add((a5 as u64))), ix_on(v637, v640), 1);
																					v644 = any(&v638);
																					if v644 {
																						v666 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v638, a0, v72, v73, v626);
																						v667 = bsl_r(v638, v666, v643);
																						v670 = v667;
																						break 'b180;
																					} else {
																						v670 = v643;
																						break 'b180;
																					}
																				}
																				v671 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v629, a0, v62, v670, 4u32);
																				v647 = v671;
																				break 'b174;
																			} else {
																				v647 = splat64(v43 as u64);
																				break 'b174;
																			}
																		}
																		v648 = bsl_w(v630, splat64(v78 as u64), v647);
																		v653 = and_r(v627, eq64(and_r(shrv64(v415, and_r(lo::<2, 4>(cat_w(v625, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v655 = and_r(v653, ne64(v648, splat64(v78 as u64)));
																		v657 = and_r(v655, ne64(v648, splat64(v81 as u64)));
																		v660 = and_r(v657, ne64(v648, splat64(v84 as u64)));
																		v661 = and_r(v619, v660);
																		v662 = bsl_r(v661, v626, v607);
																		v663 = bic_r(v619, v417);
																		v664 = any(&v663);
																		if v664 {
																			v673 = v606.wrapping_add(1u32);
																			(v605, v606, v607) = (v663, v673, v662);
																			continue 'l137;
																		} else {
																			v453 = v662;
																			break 'b62;
																		}
																	} else {
																		v453 = v607;
																		break 'b62;
																	}
																} else {
																	v453 = v607;
																	break 'b62;
																}
															}
														} else {
															v453 = v542;
															break 'b62;
														}
													} else {
														v453 = v542;
														break 'b62;
													}
												}
											}
										} else {
											v453 = v447;
											break 'b62;
										}
									}
									'b70: {
										v457 = bsl_w(v432, orr_r(v415, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v453, R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
										v458 = cne_r(a7, splat(4294967295u32 as u32));
										v461 = and_r(v458, clt_r(v453, splat(64u32 as u32)));
										v462 = and_r(v432, v461);
										v463 = bic_r(v432, v461);
										v465 = add_r(a7, mul_r(splat(4u32 as u32), v453));
										v468 = ld_u32(base_on(&v462, 0u64.wrapping_add((a5 as u64))), ix_on(v462, v465), 1);
										v469 = any(&v463);
										if v469 {
											v676 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v463, a0, v72, v73, v453);
											v677 = bsl_r(v463, v676, v468);
											v680 = v677;
											break 'b70;
										} else {
											v680 = v468;
											break 'b70;
										}
									}
									'b83: {
										v681 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v682 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v432, a0, v62, v680, 2u32);
										{ let i = words2(iota(0)); stj_u64(v432, v682, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v684 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v432, a0, v62, v680, 3u32);
										v685 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v62, v680, 4u32);
										v686 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v62, v680, 5u32);
										v687 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v688 = i3480571d1c4d59ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v432, a0, v72, v73, v687, v684);
										v690 = eq64(v685, splat64(v84 as u64));
										v691 = and_r(v432, v690);
										v692 = any(&v691);
										if v692 {
											v694 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words2(iota(0)); stj_u32(v691, v416, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v696 = ief6289882fdc9fa4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v691, splat64(a0 as u64), splat64(a1 as u64), a4, v416, v72, v73, v680, v85, v694);
											v698 = cne_r(v696, splat(0u32 as u32));
											v699 = and_r(v691, v698);
											v700 = bsl_r(v699, v696, v418);
											v701 = orr_r(v417, v699);
											v702 = bic_r(v691, v701);
											v703 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v704 = bsl_r(v702, v703, v416);
											(v707, v708, v709, v710) = (v702, v701, v704, v700);
											break 'b83;
										} else {
											(v707, v708, v709, v710) = (v35, v417, v416, v418);
											break 'b83;
										}
									}
									'b103: {
										v711 = bic_r(v432, v707);
										v712 = bic_r(v711, v708);
										v713 = any(&v712);
										if v713 {
											'b113: {
												if v436 {
													v727 = bsl_r(v712, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
													v730 = v727;
													break 'b113;
												} else {
													v730 = splat(if v436 { u32::MAX } else { 0 });
													break 'b113;
												}
											}
											v731 = ceq_r(v105, splat(4294967295u32 as u32));
											v732 = eq64(v685, splat64(v78 as u64));
											v734 = orr_r(v731, v732);
											v735 = bic_r(v712, v734);
											v736 = v730;
											v737 = bic_r(v735, v736);
											v739 = clt_r(v453, v103);
											v740 = bic_r(v737, v739);
											v743 = bsl_r(v735, bsl_r(v737, bsl_r(v740, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v745, v746, v747, v748, v749, v750, v751) = (v712, 0u32, v710, v708, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v419);
											'l122: loop {
												'b130: {
													v752 = any(&v745);
													if v752 {
														v763 = clt_r(splat(v746 as u32), v688);
														v764 = and_r(v745, v763);
														v765 = any(&v764);
														if v765 {
															'b140: {
																v768 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v770 = i02a47badb9b6716c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v764, a0, v72, v73, v768, v684, ((v746 as i64)));
																v772 = ceq_r(v770, splat(4294967295u32 as u32));
																v773 = and_r(v764, v772);
																v774 = bsl_r(v773, splat(8u32 as u32), v747);
																v775 = orr_r(v748, v773);
																v776 = bic_r(v764, v775);
																v777 = any(&v776);
																if v777 {
																	v780 = cat_w(v770, R([vdupq_n_u32(0); 2]));
																	v781 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v782 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v776, splat64(a0 as u64), v72, v780, v781);
																	v784 = ceq_r(v782, splat(0u32 as u32));
																	v785 = and_r(v776, v784);
																	v786 = bsl_r(v785, splat(8u32 as u32), v774);
																	v787 = orr_r(v775, v785);
																	v788 = bic_r(v776, v787);
																	v789 = any(&v788);
																	if v789 {
																		'b152: {
																			v799 = ceq_r(v782, splat(1u32 as u32));
																			v800 = v799;
																			v801 = and_r(v788, v800);
																			v802 = any(&v801);
																			if v802 {
																				v805 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v806 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v801, splat64(a1 as u64), a4, v709, v805);
																				v808 = bsl_r(v801, ceq_r(v806, splat(4294967295u32 as u32)), v799);
																				v811 = v808;
																				break 'b152;
																			} else {
																				v811 = v799;
																				break 'b152;
																			}
																		}
																		v812 = v811;
																		v813 = and_r(v788, v812);
																		v814 = bsl_r(v813, splat(if true { u32::MAX } else { 0 }), v749);
																		v816 = ceq_r(v782, splat(6u32 as u32));
																		v817 = and_r(v788, v816);
																		v818 = bsl_r(v817, splat(if true { u32::MAX } else { 0 }), v750);
																		(v792, v793, v794, v795) = (v787, v786, v814, v818);
																		break 'b140;
																	} else {
																		(v792, v793, v794, v795) = (v787, v786, v749, v750);
																		break 'b140;
																	}
																} else {
																	(v792, v793, v794, v795) = (v775, v774, v749, v750);
																	break 'b140;
																}
															}
															v796 = bic_r(v764, v792);
															v797 = any(&v796);
															if v797 {
																v820 = v746.wrapping_add(1u32);
																(v745, v746, v747, v748, v749, v750, v751) = (v796, v820, v793, v792, v794, v795, v770);
																continue 'l122;
															} else {
																(v754, v755, v756, v757, v758) = (v792, v793, v794, v795, v770);
																break 'b130;
															}
														} else {
															(v754, v755, v756, v757, v758) = (v748, v747, v749, v750, v751);
															break 'b130;
														}
													} else {
														(v754, v755, v756, v757, v758) = (v748, v747, v749, v750, v751);
														break 'b130;
													}
												}
												v759 = bic_r(v712, v754);
												v760 = any(&v759);
												if v760 {
													'b149: {
														v823 = v732;
														v824 = bic_r(v759, v823);
														v825 = any(&v824);
														if v825 {
															v828 = if7db5af535b9c39b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v824, a1, v686, v688);
															v829 = bsl_r(v824, v828, splat(4294967295u32 as u32));
															v832 = v829;
															break 'b149;
														} else {
															v832 = splat(4294967295u32 as u32);
															break 'b149;
														}
													}
													'b157: {
														v833 = and_r(v759, v823);
														v834 = any(&v833);
														if v834 {
															(v843, v844, v845) = (v833, 0u32, splat(4294967295u32 as u32));
															'l156: loop {
																'b168: {
																	v846 = any(&v843);
																	if v846 {
																		'b175: {
																			v867 = (v844 < 6u32);
																			if v867 {
																				v871 = bsl_r(v843, ceq_r(v845, splat(4294967295u32 as u32)), splat(if v867 { u32::MAX } else { 0 }));
																				v874 = v871;
																				break 'b175;
																			} else {
																				v874 = splat(if v867 { u32::MAX } else { 0 });
																				break 'b175;
																			}
																		}
																		v875 = v874;
																		v876 = and_r(v843, v875);
																		v877 = any(&v876);
																		if v877 {
																			'b198: {
																				v883 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v844))) as u64)));
																				v884 = (((v883 as u64)) as *const u32).read_unaligned();
																				v886 = (((v884 as i64)) != (0i64 as i64));
																				if v886 {
																					v889 = (((v883 as u64)) as *const u32).read_unaligned();
																					v892 = bsl_r(v876, eq64(splat64(((v889 as i64)) as u64), v686), splat(if v886 { u32::MAX } else { 0 }));
																					v895 = v892;
																					break 'b198;
																				} else {
																					v895 = splat(if v886 { u32::MAX } else { 0 });
																					break 'b198;
																				}
																			}
																			v896 = v895;
																			v897 = and_r(v876, v896);
																			v898 = bsl_r(v897, splat(v844 as u32), v845);
																			v899 = bic_r(v876, v754);
																			v900 = any(&v899);
																			if v900 {
																				v902 = v844.wrapping_add(1u32);
																				(v843, v844, v845) = (v899, v902, v898);
																				continue 'l156;
																			} else {
																				v848 = v898;
																				break 'b168;
																			}
																		} else {
																			v848 = v845;
																			break 'b168;
																		}
																	} else {
																		v848 = v845;
																		break 'b168;
																	}
																}
																v849 = bic_r(v833, v754);
																v851 = ceq_r(v848, splat(4294967295u32 as u32));
																v852 = and_r(v849, v851);
																v853 = bsl_r(v852, splat(7u32 as u32), v755);
																v854 = orr_r(v754, v852);
																v855 = bic_r(v849, v707);
																v856 = bic_r(v855, v854);
																v858 = orr_r(v756, v757);
																v859 = and_r(v856, v858);
																v860 = bsl_r(v859, splat(5u32 as u32), v853);
																v861 = orr_r(v854, v859);
																v862 = bic_r(v856, v707);
																v863 = bic_r(v862, v861);
																v864 = bsl_r(v863, splat(5u32 as u32), v758);
																v865 = bsl_r(v863, v848, v420);
																(v838, v839, v840, v841) = (v860, v861, v864, v865);
																break 'b157;
															}
														} else {
															(v838, v839, v840, v841) = (v755, v754, v758, v420);
															break 'b157;
														}
													}
													'b171: {
														if v825 {
															v906 = eq64(v685, splat64(v81 as u64));
															v907 = and_r(v824, v906);
															v908 = bic_r(v824, v906);
															v911 = and_r(ceq_r(v730, R([vdupq_n_u32(0); 2])), v756);
															v912 = and_r(v907, v911);
															v913 = bsl_r(v912, splat(4u32 as u32), v838);
															v914 = orr_r(v839, v912);
															v915 = bic_r(v907, v707);
															v916 = bic_r(v915, v914);
															v917 = bic_r(v916, v736);
															v919 = bsl_r(v916, bsl_r(v917, splat(4u32 as u32), splat(1u32 as u32)), v840);
															v921 = ceq_r(v832, splat(4294967295u32 as u32));
															v922 = bic_r(v916, v921);
															v924 = bsl_r(v916, bsl_r(v922, v832, splat(255u32 as u32)), v841);
															v925 = bsl_r(v916, splat(1u32 as u32), splat(0u32 as u32));
															v926 = any(&v908);
															if v926 {
																'b187: {
																	v938 = and_r(v757, v106);
																	v941 = orr_r(v756, and_r(v938, ceq_r(v109, R([vdupq_n_u32(0); 2]))));
																	v942 = v941;
																	v943 = bic_r(v908, v942);
																	v944 = any(&v943);
																	if v944 {
																		'b194: {
																			v947 = v106;
																			v948 = and_r(v943, v947);
																			v949 = any(&v948);
																			if v949 {
																				'b199: {
																					v966 = eq64(v686, v74);
																					v967 = v966;
																					v968 = bic_r(v948, v967);
																					v969 = any(&v968);
																					if v969 {
																						v975 = iaffda75f34593dfa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v968, a0, v686);
																						v976 = bsl_r(v968, v975, v966);
																						v979 = v976;
																						break 'b199;
																					} else {
																						v979 = v966;
																						break 'b199;
																					}
																				}
																				v980 = bsl_r(v948, v979, v106);
																				v972 = v980;
																				break 'b194;
																			} else {
																				v972 = v106;
																				break 'b194;
																			}
																		}
																		v973 = bsl_r(v943, v972, v941);
																		v952 = v973;
																		break 'b187;
																	} else {
																		v952 = v941;
																		break 'b187;
																	}
																}
																v955 = orr_r(v730, and_r(v952, v421));
																v956 = bic_r(v908, v955);
																v957 = v952;
																v958 = bic_r(v956, v957);
																v961 = bsl_r(v908, bsl_r(v956, bsl_r(v958, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v919);
																v962 = bic_r(v908, v921);
																v964 = bsl_r(v908, bsl_r(v962, v832, splat(255u32 as u32)), v924);
																(v929, v930, v931, v932, v933) = (v914, v961, v964, v925, v913);
																break 'b171;
															} else {
																(v929, v930, v931, v932, v933) = (v914, v919, v924, v925, v913);
																break 'b171;
															}
														} else {
															(v929, v930, v931, v932, v933) = (v839, v840, v841, splat(0u32 as u32), v838);
															break 'b171;
														}
													}
													v934 = bic_r(v759, v707);
													v935 = bic_r(v934, v929);
													v936 = any(&v935);
													if v936 {
														'b197: {
															v982 = ceq_r(v930, splat(1u32 as u32));
															v985 = orr_r(v982, ceq_r(v930, splat(2u32 as u32)));
															v986 = and_r(v935, v985);
															v987 = any(&v986);
															if v987 {
																'b200: {
																	v991 = ceq_r(v832, splat(4294967295u32 as u32));
																	v992 = bic_r(v986, v991);
																	v993 = any(&v992);
																	if v993 {
																		v1049 = ceq_r(v832, splat(2u32 as u32));
																		v1050 = bic_r(v992, v1049);
																		v1052 = ceq_r(v832, splat(3u32 as u32));
																		v1053 = bic_r(v1050, v1052);
																		v1055 = ceq_r(v832, splat(6u32 as u32));
																		v1056 = bic_r(v1053, v1055);
																		v1060 = bsl_r(v992, bsl_r(v1050, bsl_r(v1053, bsl_r(v1056, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1063 = v1060;
																		break 'b200;
																	} else {
																		v1063 = splat(4294967295u32 as u32);
																		break 'b200;
																	}
																}
																'b210: {
																	v1065 = cne_r(v1063, splat(4294967295u32 as u32));
																	v1066 = and_r(v986, v1065);
																	v1067 = any(&v1066);
																	if v1067 {
																		'b214: {
																			v1069 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1071 = i9cf921746b60fa3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1066, a0, v72, v73, v1069, v684, cat_w(v1063, R([vdupq_n_u32(0); 2])));
																			v1072 = cne_r(v1071, splat(4294967295u32 as u32));
																			v1073 = v1072;
																			v1074 = and_r(v1066, v1073);
																			v1075 = any(&v1074);
																			if v1075 {
																				v1085 = cat_w(v1071, R([vdupq_n_u32(0); 2]));
																				v1086 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1087 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1074, splat64(a0 as u64), v72, v1085, v1086);
																				v1089 = bsl_r(v1074, ceq_r(v1087, splat(1u32 as u32)), v1072);
																				v1092 = v1089;
																				break 'b214;
																			} else {
																				v1092 = v1072;
																				break 'b214;
																			}
																		}
																		v1093 = v1092;
																		v1094 = and_r(v1066, v1093);
																		v1095 = any(&v1094);
																		if v1095 {
																			v1097 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1098 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1099 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1094, splat64(a1 as u64), a4, v709, v1098);
																			v1101 = cne_r(v1099, splat(4294967295u32 as u32));
																			v1102 = and_r(v1094, v1101);
																			v1103 = any(&v1102);
																			if v1103 {
																				'b235: {
																					v1108 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1099, splat(1u32 as u32))));
																					v1111 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1102, v1108), 1);
																					v1113 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1114 = clt_r(v1113, splat(6u32 as u32));
																					v1115 = v1114;
																					v1116 = and_r(v1102, v1115);
																					v1117 = any(&v1116);
																					if v1117 {
																						v1121 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1111.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1123 = ceq_r(v1113, splat(2u32 as u32));
																						v1124 = bic_r(v1116, v1123);
																						v1126 = ceq_r(v1113, splat(3u32 as u32));
																						v1127 = bic_r(v1124, v1126);
																						v1129 = ceq_r(v1113, splat(6u32 as u32));
																						v1130 = bic_r(v1127, v1129);
																						v1135 = bsl_r(v1116, ceq_r(v1121, bsl_r(v1124, bsl_r(v1127, bsl_r(v1130, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1114);
																						v1138 = v1135;
																						break 'b235;
																					} else {
																						v1138 = v1114;
																						break 'b235;
																					}
																				}
																				v1139 = v1138;
																				v1140 = and_r(v1102, v1139);
																				v1141 = bsl_r(v1140, v1111, splat(4294967295u32 as u32));
																				v1078 = v1141;
																				break 'b210;
																			} else {
																				v1078 = splat(4294967295u32 as u32);
																				break 'b210;
																			}
																		} else {
																			v1078 = splat(4294967295u32 as u32);
																			break 'b210;
																		}
																	} else {
																		v1078 = splat(4294967295u32 as u32);
																		break 'b210;
																	}
																}
																'b221: {
																	v1080 = cne_r(v1078, splat(4294967295u32 as u32));
																	v1081 = and_r(v986, v1080);
																	v1082 = bic_r(v986, v1080);
																	v1083 = any(&v1081);
																	if v1083 {
																		v1144 = bsl_r(v1081, and_r(v1078, splat(255u32 as u32)), splat(255u32 as u32));
																		v1147 = v1144;
																		break 'b221;
																	} else {
																		v1147 = splat(255u32 as u32);
																		break 'b221;
																	}
																}
																v1152 = orr_r(ceq_r(and_r(v75, ceq_r(v832, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v730);
																v1153 = and_r(v1082, v1152);
																v1154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1155 = bsl_r(v1153, v1154, splat(4294967295u32 as u32));
																v1156 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1157 = bsl_r(v1153, v1156, v1147);
																v1158 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stj_u32(v1153, add_r(v1158, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v996, v997) = (v1155, v1157);
																break 'b197;
															} else {
																(v996, v997) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b197;
															}
														}
														v999 = add_r(a4, mul_r(splat(4u32 as u32), v709));
														{ let i = words2(v999); stj_u32(v935, v930, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1005 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(1u32 as u32))));
														v1007 = add64(splat64(a1 as u64), cat_w(v1005, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1005); stj_u32(v935, (lo::<2, 4>(v686)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1012 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(2u32 as u32))));
														{ let i = words2(v1012); stj_u32(v935, v688, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1018 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(3u32 as u32))));
														v1020 = add64(splat64(a1 as u64), cat_w(v1018, R([vdupq_n_u32(0); 2])));
														v1022 = orr_r(v931, R(core::array::from_fn(|r| vshlq_u32(v743.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v1018); stj_u32(v935, orr_r(v1022, R(core::array::from_fn(|r| vshlq_u32(v932.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1028 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(4u32 as u32))));
														v1030 = add64(splat64(a1 as u64), cat_w(v1028, R([vdupq_n_u32(0); 2])));
														v1031 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words2(v1028); stj_u32(v935, (lo::<2, 4>(v1031)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1036 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(5u32 as u32))));
														v1038 = add64(splat64(a1 as u64), cat_w(v1036, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1036); stj_u32(v935, (lo::<2, 4>(v684)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1043 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(6u32 as u32))));
														{ let i = words2(v1043); stj_u32(v935, v996, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1162, v1163, v1164) = (v935, 0u32, splat(0u32 as u32));
														'l201: loop {
															'b213: {
																v1165 = any(&v1162);
																if v1165 {
																	v1184 = clt_r(splat(v1163 as u32), v688);
																	v1185 = and_r(v1162, v1184);
																	v1186 = any(&v1185);
																	if v1186 {
																		'b224: {
																			v1189 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1191 = i02a47badb9b6716c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1185, a0, v72, v73, v1189, v684, ((v1163 as i64)));
																			v1192 = cat_w(v1191, R([vdupq_n_u32(0); 2]));
																			v1193 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1194 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1185, splat64(a0 as u64), v72, v1192, v1193);
																			v1195 = add_r(v709, splat(8u32 as u32));
																			v1197 = add_r(v1195, splat(4u32.wrapping_mul(v1163) as u32));
																			v1199 = add_r(a4, mul_r(splat(4u32 as u32), v1197));
																			v1201 = add64(splat64(a1 as u64), cat_w(v1199, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1199); stj_u32(v1185, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1204 = ceq_r(v1194, splat(1u32 as u32));
																			v1205 = and_r(v1185, v1204);
																			v1206 = any(&v1205);
																			if v1206 {
																				v1209 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1210 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1205, splat64(a1 as u64), a4, v1197, v1209);
																				v1211 = cne_r(v1210, splat(4294967295u32 as u32));
																				v1214 = and_r(v1211, cge_r(v1210, v709));
																				v1215 = and_r(v1205, v1214);
																				v1216 = bic_r(v1205, v1214);
																				v1217 = bsl_r(v1215, splat(3u32 as u32), v1194);
																				v1220 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1210, splat(1u32 as u32))));
																				v1222 = add64(splat64(a1 as u64), cat_w(v1220, R([vdupq_n_u32(0); 2])));
																				v1223 = ld_u32(base_on(&v1215, 0u64.wrapping_add((a1 as u64))), ix_on(v1215, v1220), 1);
																				v1224 = bsl_r(v1215, v1223, splat(0u32 as u32));
																				v1225 = any(&v1216);
																				if v1225 {
																					v1268 = v1211;
																					v1269 = and_r(v1216, v1268);
																					v1270 = bic_r(v1216, v1268);
																					v1271 = bsl_r(v1269, splat(2u32 as u32), v1217);
																					v1272 = ld_u32(base_on(&v1269, 0u64.wrapping_add((a1 as u64))), ix_on(v1269, v1220), 1);
																					v1273 = bsl_r(v1269, v1272, v1224);
																					v1274 = any(&v1270);
																					if v1274 {
																						'b236: {
																							v1278 = and_r(v75, cne_r(v832, splat(4294967295u32 as u32)));
																							v1281 = and_r(v1278, splat(if ((v1163 == 0u32)) { u32::MAX } else { 0 }));
																							v1282 = and_r(v1270, v1281);
																							v1283 = bic_r(v1270, v1281);
																							v1284 = any(&v1282);
																							if v1284 {
																								v1287 = bsl_r(v1282, splat(65535u32 as u32), v1273);
																								v1290 = v1287;
																								break 'b236;
																							} else {
																								v1290 = v1273;
																								break 'b236;
																							}
																						}
																						v1291 = any(&v1283);
																						if v1291 {
																							v1294 = ceq_r(v832, splat(4294967295u32 as u32));
																							v1295 = bic_r(v1283, v1294);
																							v1298 = orr_r(v997, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1295, v832, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1301 = bsl_r(v1283, orr_r(v1298, splat(v1163.wrapping_shl(16u32 as u32) as u32)), v1290);
																							(v1228, v1229) = (v1271, v1301);
																							break 'b224;
																						} else {
																							(v1228, v1229) = (v1271, v1290);
																							break 'b224;
																						}
																					} else {
																						(v1228, v1229) = (v1271, v1273);
																						break 'b224;
																					}
																				} else {
																					(v1228, v1229) = (v1217, v1224);
																					break 'b224;
																				}
																			} else {
																				(v1228, v1229) = (v1194, splat(0u32 as u32));
																				break 'b224;
																			}
																		}
																		v1230 = ceq_r(v1228, splat(2u32 as u32));
																		v1232 = orr_r(v1230, ceq_r(v1228, splat(4u32 as u32)));
																		v1235 = orr_r(v1232, ceq_r(v1228, splat(5u32 as u32)));
																		v1236 = and_r(v1185, v1235);
																		v1239 = bsl_r(v1236, orr_r(v1164, splat(1u32.wrapping_shl(v1163 as u32) as u32)), v1164);
																		{ let i = words2(v1199); stj_u32(v1185, v1228, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1243 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(1u32 as u32))));
																		{ let i = words2(v1243); stj_u32(v1185, v1229, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1249 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(2u32 as u32))));
																		v1251 = add64(splat64(a1 as u64), cat_w(v1249, R([vdupq_n_u32(0); 2])));
																		v1252 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1249); stj_u32(v1185, (lo::<2, 4>(v1252)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1257 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1197, splat(3u32 as u32))));
																		v1259 = add64(splat64(a1 as u64), cat_w(v1257, R([vdupq_n_u32(0); 2])));
																		v1260 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1257); stj_u32(v1185, (lo::<2, 4>(shr64(v1260, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1265 = bic_r(v1185, v929);
																		v1266 = any(&v1265);
																		if v1266 {
																			v1304 = v1163.wrapping_add(1u32);
																			(v1162, v1163, v1164) = (v1265, v1304, v1239);
																			continue 'l201;
																		} else {
																			v1167 = v1239;
																			break 'b213;
																		}
																	} else {
																		v1167 = v1164;
																		break 'b213;
																	}
																} else {
																	v1167 = v1164;
																	break 'b213;
																}
															}
															v1170 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v709, splat(7u32 as u32))));
															{ let i = words2(v1170); stj_u32(v935, v1167, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1177 = bsl_r(v935, add_r(v709, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v688))), v709);
															v1179 = ne64(v685, splat64(v78 as u64));
															v1180 = and_r(v935, v1179);
															v1181 = bsl_r(v1180, splat(if false { u32::MAX } else { 0 }), v421);
															(v717, v718, v719, v720, v721, v722) = (v929, v1177, v933, v930, v931, v1181);
															break 'b103;
														}
													} else {
														(v717, v718, v719, v720, v721, v722) = (v929, v709, v933, v930, v931, v421);
														break 'b103;
													}
												} else {
													(v717, v718, v719, v720, v721, v722) = (v754, v709, v755, v758, v420, v421);
													break 'b103;
												}
											}
										} else {
											(v717, v718, v719, v720, v721, v722) = (v708, v709, v710, v419, v420, v421);
											break 'b103;
										}
									}
									v723 = bic_r(v432, v717);
									v724 = any(&v723);
									if v724 {
										v1307 = v414.wrapping_add(1u32);
										(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v723, v1307, v457, v718, v717, v719, v720, v721, v722);
										continue 'l30;
									} else {
										(v424, v425, v426) = (v717, v718, v719);
										break 'b42;
									}
								} else {
									(v424, v425, v426) = (v417, v416, v418);
									break 'b42;
								}
							} else {
								(v424, v425, v426) = (v417, v416, v418);
								break 'b42;
							}
						}
						v427 = bic_r(v267, v424);
						v428 = any(&v427);
						if v428 {
							'b59: {
								v1310 = and_r(v427, v185);
								v1311 = any(&v1310);
								if v1311 {
									v1315 = add_r(a4, mul_r(splat(4u32 as u32), v425));
									{ let i = words2(v1315); stj_u32(v1310, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1321 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
									{ let i = words2(v1321); stj_u32(v1310, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1327 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
									{ let i = words2(v1327); stj_u32(v1310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1333 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
									{ let i = words2(v1333); stj_u32(v1310, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1339 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
									{ let i = words2(v1339); stj_u32(v1310, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
									{ let i = words2(v1345); stj_u32(v1310, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1351 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
									{ let i = words2(v1351); stj_u32(v1310, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1357 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
									{ let i = words2(v1357); stj_u32(v1310, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1361 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
									{ let i = words2(v197); stj_u32(v1310, v1361, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1363 = bsl_r(v1310, splat(0u32 as u32), v426);
									v1364 = orr_r(v424, v1310);
									(v1367, v1368) = (v1364, v1363);
									break 'b59;
								} else {
									(v1367, v1368) = (v424, v426);
									break 'b59;
								}
							}
							v1369 = bic_r(v427, v1367);
							v1370 = any(&v1369);
							if v1370 {
								v1373 = add_r(a4, mul_r(splat(4u32 as u32), v425));
								{ let i = words2(v1373); stj_u32(v1369, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1379 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
								{ let i = words2(v1379); stj_u32(v1369, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1385 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
								{ let i = words2(v1385); stj_u32(v1369, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1391 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
								{ let i = words2(v1391); stj_u32(v1369, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1397 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
								{ let i = words2(v1397); stj_u32(v1369, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1403 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
								{ let i = words2(v1403); stj_u32(v1369, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1409 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
								{ let i = words2(v1409); stj_u32(v1369, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1415, v1416, v1417, v1418, v1419) = (v1369, 0u32, v1368, v1367, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1420 = any(&v1415);
										if v1420 {
											v1429 = clt_r(splat(v1416 as u32), v111);
											v1430 = and_r(v1415, v1429);
											v1431 = any(&v1430);
											if v1431 {
												'b95: {
													v1435 = i687d1a6c0ad97d6c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1430, a0, v72, v73, v110, v110, ((v1416 as i64)));
													v1437 = ceq_r(v1435, splat(4294967295u32 as u32));
													v1438 = and_r(v1430, v1437);
													v1439 = bsl_r(v1438, splat(8u32 as u32), v1417);
													v1440 = orr_r(v1418, v1438);
													v1441 = bic_r(v1430, v1440);
													v1442 = any(&v1441);
													if v1442 {
														'b104: {
															v1445 = cat_w(v1435, R([vdupq_n_u32(0); 2]));
															v1446 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1447 = i0f04477417e2dcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1441, splat64(a0 as u64), v72, v1445, v1446);
															v1448 = add_r(v425, splat(8u32 as u32));
															v1450 = add_r(v1448, splat(4u32.wrapping_mul(v1416) as u32));
															v1452 = ceq_r(v1447, splat(1u32 as u32));
															v1453 = and_r(v1441, v1452);
															v1454 = bic_r(v1441, v1452);
															v1455 = any(&v1453);
															if v1455 {
																v1464 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1465 = i3e6e8ff649b5213a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1453, splat64(a1 as u64), a4, v425, v1464);
																v1467 = ceq_r(v1465, splat(4294967295u32 as u32));
																v1468 = and_r(v1453, v1467);
																v1469 = bsl_r(v1468, splat(6u32 as u32), v1439);
																v1470 = orr_r(v1440, v1468);
																v1471 = bic_r(v1453, v1470);
																v1472 = bsl_r(v1471, splat(2u32 as u32), v1447);
																v1475 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1465, splat(1u32 as u32))));
																v1478 = ld_u32(base_on(&v1471, 0u64.wrapping_add((a1 as u64))), ix_on(v1471, v1475), 1);
																v1479 = bsl_r(v1471, v1478, splat(0u32 as u32));
																(v1482, v1483, v1484, v1485) = (v1472, v1469, v1470, v1479);
																break 'b104;
															} else {
																(v1482, v1483, v1484, v1485) = (v1447, v1439, v1440, splat(0u32 as u32));
																break 'b104;
															}
														}
														v1487 = ceq_r(v1482, splat(6u32 as u32));
														v1488 = and_r(v1454, v1487);
														v1489 = bic_r(v1454, v1487);
														v1490 = bsl_r(v1488, splat(6u32 as u32), v1483);
														v1491 = orr_r(v1484, v1488);
														v1493 = ceq_r(v1482, splat(0u32 as u32));
														v1494 = and_r(v1489, v1493);
														v1495 = bsl_r(v1494, splat(8u32 as u32), v1490);
														v1496 = orr_r(v1491, v1494);
														v1497 = bic_r(v1441, v1496);
														v1498 = any(&v1497);
														if v1498 {
															v1502 = bsl_r(v1497, orr_r(v1419, splat(1u32.wrapping_shl(v1416 as u32) as u32)), v1419);
															v1504 = add_r(a4, mul_r(splat(4u32 as u32), v1450));
															{ let i = words2(v1504); stj_u32(v1497, v1482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1510 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1450, splat(1u32 as u32))));
															{ let i = words2(v1510); stj_u32(v1497, v1485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1516 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1450, splat(2u32 as u32))));
															v1518 = add64(splat64(a1 as u64), cat_w(v1516, R([vdupq_n_u32(0); 2])));
															v1519 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1516); stj_u32(v1497, (lo::<2, 4>(v1519)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1524 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1450, splat(3u32 as u32))));
															v1526 = add64(splat64(a1 as u64), cat_w(v1524, R([vdupq_n_u32(0); 2])));
															v1527 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1524); stj_u32(v1497, (lo::<2, 4>(shr64(v1527, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1458, v1459, v1460) = (v1496, v1495, v1502);
															break 'b95;
														} else {
															(v1458, v1459, v1460) = (v1496, v1495, v1419);
															break 'b95;
														}
													} else {
														(v1458, v1459, v1460) = (v1440, v1439, v1419);
														break 'b95;
													}
												}
												v1461 = bic_r(v1430, v1458);
												v1462 = any(&v1461);
												if v1462 {
													v1534 = v1416.wrapping_add(1u32);
													(v1415, v1416, v1417, v1418, v1419) = (v1461, v1534, v1459, v1458, v1460);
													continue 'l68;
												} else {
													(v1422, v1423, v1424) = (v1458, v1460, v1459);
													break 'b79;
												}
											} else {
												(v1422, v1423, v1424) = (v1418, v1419, v1417);
												break 'b79;
											}
										} else {
											(v1422, v1423, v1424) = (v1418, v1419, v1417);
											break 'b79;
										}
									}
									v1425 = bic_r(v1369, v1422);
									v1426 = any(&v1425);
									if v1426 {
										v1539 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
										{ let i = words2(v1539); stj_u32(v1425, v1423, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1543 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										{ let i = words2(v197); stj_u32(v1425, v1543, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1545 = bsl_r(v1425, splat(0u32 as u32), v1424);
										v90 = v1545;
										break 'b4;
									} else {
										v90 = v1424;
										break 'b4;
									}
								}
							} else {
								v90 = v1368;
								break 'b4;
							}
						} else {
							v90 = v426;
							break 'b4;
						}
					}
				} else {
					v90 = v265;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}

/// `own_live`, called.
pub(super) unsafe fn i904bd2c21bffdc53(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v15 = ia48004150b2f0934(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 2]));
		v18 = and_r(v3, v17);
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a3, splat64(60u64 as u64));
				v23 = lda_u32(v22, v19);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v19, v25);
				v27 = any(&v26);
				if v27 {
					v32 = lda_u32(v22, v26);
					v33 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a3, a4, v32);
					v34 = bsl_w(v26, v33, splat64((0i64 as i64) as u64));
					v37 = v34;
					break 'b6;
				} else {
					v37 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v19, a1, splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v18);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v50 = cne_r(v40, a2);
						v51 = and_r(v39, v50);
						v52 = any(&v51);
						if v52 {
							'b15: {
								v55 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v56 = fla((cx.fp as u64).wrapping_add(12032), 80);
								v57 = (l64(a0)[first(&v51) & 7] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v51, v59);
								v61 = any(&v60);
								if v61 {
									i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, a0, v40);
									v65 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								} else {
									i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v51, v57, v40);
									v69 = fla((cx.fp as u64).wrapping_add(24064), 80);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v51, 80);
								v74 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v75 = bsl_r(v51, v74, v41);
								v76 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v51, 80);
								v78 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v79 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v80 = v79;
								v81 = and_r(v51, v80);
								v82 = bic_r(v51, v80);
								v83 = any(&v81);
								if v83 {
									v85 = i8ac97e770289c13e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v81, v76, a3, a4);
									v87 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v85.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v90 = v87;
									break 'b18;
								} else {
									v90 = splat(v13 as u32);
									break 'b18;
								}
							}
							'b21: {
								v91 = any(&v82);
								if v91 {
									v93 = icd4d75a845eb4e45(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v82, v76, v37, a4);
									v95 = bsl_r(v82, and_r(v93, splat(1)), v90);
									v98 = v95;
									break 'b21;
								} else {
									v98 = v90;
									break 'b21;
								}
							}
							v100 = cne_r(v98, R([vdupq_n_u32(0); 2]));
							v101 = and_r(v51, v100);
							v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v42);
							v103 = orr_r(v43, v101);
							v104 = bic_r(v51, v103);
							v105 = bsl_r(v104, v75, v40);
							(v39, v40, v41, v42, v43) = (v104, v105, v75, v102, v103);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v46 = bic_r(v19, v43);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v42);
				v30 = v47;
				break 'b5;
			}
		} else {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `perm_span`, called.
pub(super) unsafe fn i9068ca621a4b61de(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i282f60a35053db8f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn i9087fec7eab60f97(cx: Cx) {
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
	ie46cf1970da5ef13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

