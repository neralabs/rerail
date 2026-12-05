//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `replace_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i5b62949225d66b55(cx: Cx) {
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
	i04e644f7983cdf1c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_step`, called.
pub(super) unsafe fn i5b76a35f3218b260(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
	v17 = lda_u32(add64(a0, cat_w(add_r(v12, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
	v21 = lda_u32(add64(a0, cat_w(add_r(v17, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v42 = lda_u32(add64(a0, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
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

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn i5b8a3594c96db459(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = ic85bdf1a9e246c09(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `same_cols`, called.
pub(super) unsafe fn i5bb063fd31d9064f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i5ae6047e3b9e4f1a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, splat64(v28 as u64));
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i5bc8f278fcaec384(cx: Cx) {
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
	i7511d6b2c05c2a1a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `pcol_whole`, called.
pub(super) unsafe fn i5c0724b5e8f3c829(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(0u64 as u64)), v3);
			v16 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<2, 4>(cat_w(v14, R([vdupq_n_u32(0); 2]))), splat(63)));
				v30 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i64e39209107062ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `blk`, called.
pub(super) unsafe fn i5c1fe0f335e0e672(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<2>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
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
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `clif_f16_end_of`, called.
pub(super) unsafe fn i5c22de24ffd1ee6b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ia0dd524039fe2657(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i5d8db046ba0dd723(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ib3fee7850d5b7c8d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `rl_find`, called.
pub(super) unsafe fn i5c3a197d091b2641(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v19: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, 0u32, splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(320u64 as u64)), v21);
						v36 = bsl_r(v21, v35, v23);
						v38 = clt_r(splat(v22 as u32), v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v49 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64)) as u64)), v39);
							v50 = bsl_r(v39, v49, v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, splat(v22 as u32), v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v60 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24, v25, v26) = (v56, v60, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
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
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `atom_is`, called.
pub(super) unsafe fn i5c8c857358ae1dce(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = i36f0cd10f8c3c2d7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = i36f0cd10f8c3c2d7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = ie1e8e25430a039ed(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v14, v8);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v67, v66);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v67, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v95, v94);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v47, v45, v46);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = ie1e8e25430a039ed(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v72, v70);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn i5c9177da56988d13(cx: Cx) {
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
	ic05ccfb31355d983(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_claimant`, called.
pub(super) unsafe fn i5ce858d7ffc83f91(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: u32, a10: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = ib233f4b411fd8461(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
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
			v54 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, a9);
			v56 = i00df6bb6faeba488(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = id2ac8caad84bb7a0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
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

/// `wave_seed_seed`'s chunk of every lane.
pub(super) unsafe fn i5cfa5c4f2570092d(cx: Cx) {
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
	i98848aa72f2271d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_finish_items_inner`, called.
pub(super) unsafe fn i5d28f4aff12bc8d3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words2(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i5d8db046ba0dd723(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `consolidate_rowsout_items_inner`, called.
pub(super) unsafe fn i5e0e39a8d22061f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = ib11e971b413f22f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_b`, called.
pub(super) unsafe fn i5e46e47685ff1e4c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: bool) -> i64 {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i647eca984710b967(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, v10.wrapping_add(a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = (0i64 as i64);
			break 'b6;
		}
	}
	return v21;
}

/// `wv_head_key`, called.
pub(super) unsafe fn i5e863c8835847f29(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	v0 = k;
	v15 = add_r(a8, splat(8u32 as u32));
	v18 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v15), 1);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = if56c8499e7fc6aff(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `wv_xwalk`, called.
pub(super) unsafe fn i5ea81e2fc3e482cc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v27: i32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v278: u64;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v296: u64;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v316: u64;
	let mut v318: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v335: bool;
	let mut v386: u64;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v398: bool;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: bool;
	let mut v151: u32;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v360: R<4>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v401: R<2>;
	let mut v178: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v383: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v457: R<4>;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v468: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v536: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v260: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v516: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v611: bool;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v626: R<4>;
	let mut v628: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v636: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v593: R<2>;
	let mut v651: bool;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v754: R<2>;
	let mut v755: u32;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v666: R<4>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v676: u32;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v759: bool;
	let mut v680: bool;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: bool;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v784: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v804: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v728: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v825: u32;
	let mut v749: u32;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v37 = add_r(a2, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = id8c06c5274850e59(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v40);
		v43 = ceq_r(v41, splat(4294967295u32 as u32));
		v44 = and_r(v2, v43);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = add_r(a2, splat(12u32 as u32));
				v50 = add64(splat64(v34 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
				v51 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v45, v48), 1);
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v45, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v56, v48), 1);
						v64 = and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v65 = v36.wrapping_add(324u64);
						v66 = (((v65 as u64)) as *const u32).read_unaligned();
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v66 as u32), a1), splat(2u32 as u32))));
						v73 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v56, v70), 1);
						v75 = i6032f50d4af5477a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v56, a0, a1, v41, v64, v73);
						v76 = a0.wrapping_add(200u64);
						v77 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v56, v32, v76, v41);
						v79 = ceq_r(v75, splat(4294967295u32 as u32));
						v80 = and_r(v56, v79);
						v81 = any(&v80);
						if v81 {
							'b14: {
								v91 = cne_r(v77, splat(4294967295u32 as u32));
								v92 = and_r(v80, v91);
								v93 = bic_r(v80, v91);
								v94 = any(&v92);
								if v94 {
									v102 = i69e6687539f05bd0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v92, a0, a1, a2, v77, a3, a4, a5, 0u32);
									v105 = v102;
									break 'b14;
								} else {
									v105 = splat(v12 as u32);
									break 'b14;
								}
							}
							v107 = bsl_r(v80, bsl_r(v93, splat(0u32 as u32), v105), splat(0u32 as u32));
							v108 = orr_r(v44, v80);
							(v97, v98) = (v108, v107);
							break 'b11;
						} else {
							(v97, v98) = (v44, splat(0u32 as u32));
							break 'b11;
						}
					}
					v99 = bic_r(v56, v97);
					v100 = any(&v99);
					if v100 {
						v110 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v99, v48), 1);
						v113 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v117 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(2u32 as u32))));
						v120 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v99, v117), 1);
						v123 = and_r(v113, ceq_r(v120, splat(4294967295u32 as u32)));
						v124 = and_r(v99, v123);
						v125 = bsl_r(v124, splat(0u32 as u32), v98);
						v126 = orr_r(v97, v124);
						v127 = bic_r(v99, v126);
						v128 = any(&v127);
						if v128 {
							'b29: {
								v131 = v113;
								v132 = and_r(v127, v131);
								v133 = bic_r(v127, v131);
								v134 = any(&v132);
								if v134 {
									v137 = ifc4dad2db516b890(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v132, a0, v120);
									v140 = v137;
									break 'b29;
								} else {
									v140 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b40: {
								v141 = bsl_r(v133, splat(0u32 as u32), v140);
								v142 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, v32, v76, v41);
								v143 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v127, v48), 1);
								v146 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v147 = v146;
								v148 = and_r(v127, v147);
								v149 = any(&v148);
								if v149 {
									v151 = (((v65 as u64)) as *const u32).read_unaligned();
									v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), a1), splat(2u32 as u32))));
									v158 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v148, v155), 1);
									v161 = bsl_r(v148, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v146);
									v164 = v161;
									break 'b40;
								} else {
									v164 = v146;
									break 'b40;
								}
							}
							v165 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v166 = fla((cx.fp as u64).wrapping_add(22784), 352);
							ifdc578c86ed64354(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, a0, a1, a2, v41, v75);
							v168 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v127, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v127, 352);
							v171 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v127, v165);
							(v173, v174, v175, v176, v177) = (v127, v171, v126, splat(0u32 as u32), v125);
							'l45: loop {
								'b59: {
									v178 = any(&v173);
									if v178 {
										v187 = cne_r(v174, splat(4294967295u32 as u32));
										v188 = and_r(v173, v187);
										v189 = any(&v188);
										if v189 {
											'b72: {
												v192 = and_r(v188, v131);
												v193 = any(&v192);
												if v193 {
													'b79: {
														v196 = cge_r(v174, v141);
														v197 = v196;
														v198 = bic_r(v192, v197);
														v199 = any(&v198);
														if v199 {
															v209 = ia8e1b74b416df21b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v198, splat64(a0 as u64), v120, v174);
															v211 = bsl_r(v198, ceq_r(v209, R([vdupq_n_u32(0); 2])), v196);
															v214 = v211;
															break 'b79;
														} else {
															v214 = v196;
															break 'b79;
														}
													}
													v215 = bsl_r(v192, v214, v113);
													v202 = v215;
													break 'b72;
												} else {
													v202 = v113;
													break 'b72;
												}
											}
											'b89: {
												v203 = v202;
												v204 = and_r(v188, v203);
												v205 = bic_r(v188, v204);
												v206 = bic_r(v205, v175);
												v207 = any(&v206);
												if v207 {
													v217 = ib1edf94ce543982e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v206, a0, a1, a2, v41, v75, v174);
													v219 = ceq_r(v217, R([vdupq_n_u32(0); 2]));
													v220 = and_r(v206, v219);
													v221 = orr_r(v204, v220);
													v222 = bic_r(v206, v221);
													v223 = bic_r(v222, v175);
													v224 = any(&v223);
													if v224 {
														'b100: {
															v233 = cne_r(v142, splat(4294967295u32 as u32));
															v234 = v233;
															v235 = and_r(v223, v234);
															v236 = any(&v235);
															if v236 {
																v239 = ie85a7160795eeeb5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v235, a0, v32, v76, v41, v142, v75, v174, v164);
																v241 = bsl_r(v235, ceq_r(v239, R([vdupq_n_u32(0); 2])), v233);
																v244 = v241;
																break 'b100;
															} else {
																v244 = v233;
																break 'b100;
															}
														}
														v245 = v244;
														v246 = and_r(v223, v245);
														v247 = orr_r(v221, v246);
														v248 = bic_r(v223, v247);
														v249 = bic_r(v248, v175);
														v250 = any(&v249);
														if v250 {
															v252 = i9ddd6cbc5fe32940(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v249, a0, a1, a2, v174, splat((1i64 as i32) as u32), a4, a5, v176);
															v253 = bsl_r(v249, v252, v176);
															if a3 {
																v256 = bsl_r(v249, v252, v177);
																v257 = orr_r(v175, v249);
																(v227, v228, v229) = (v257, v253, v256);
																break 'b89;
															} else {
																(v227, v228, v229) = (v175, v253, v177);
																break 'b89;
															}
														} else {
															(v227, v228, v229) = (v175, v176, v177);
															break 'b89;
														}
													} else {
														(v227, v228, v229) = (v175, v176, v177);
														break 'b89;
													}
												} else {
													(v227, v228, v229) = (v175, v176, v177);
													break 'b89;
												}
											}
											v230 = bic_r(v188, v227);
											v231 = any(&v230);
											if v231 {
												v260 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v230, v165);
												(v173, v174, v175, v176, v177) = (v230, v260, v227, v228, v229);
												continue 'l45;
											} else {
												(v180, v181, v182) = (v227, v228, v229);
												break 'b59;
											}
										} else {
											(v180, v181, v182) = (v175, v176, v177);
											break 'b59;
										}
									} else {
										(v180, v181, v182) = (v175, v176, v177);
										break 'b59;
									}
								}
								v183 = bic_r(v127, v180);
								v184 = any(&v183);
								if v184 {
									'b82: {
										v264 = cne_r(v142, splat(4294967295u32 as u32));
										v265 = and_r(v183, v264);
										v266 = bic_r(v183, v264);
										v267 = any(&v265);
										if v267 {
											v270 = icefb255cab1fb1d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v265, a0, a1, a2, v142, a3, a4, a5, v181);
											v273 = v270;
											break 'b82;
										} else {
											v273 = splat(v12 as u32);
											break 'b82;
										}
									}
									v275 = bsl_r(v183, bsl_r(v266, v181, v273), v182);
									v276 = orr_r(v180, v183);
									(v84, v85, v86) = (v276, v275, v181);
									break 'b8;
								} else {
									(v84, v85, v86) = (v180, v182, v181);
									break 'b8;
								}
							}
						} else {
							(v84, v85, v86) = (v126, v125, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v84, v85, v86) = (v97, v98, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v84, v85, v86) = (v44, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v87 = bic_r(v45, v84);
			v88 = any(&v87);
			if v88 {
				'b23: {
					v278 = a0.wrapping_add(200u64);
					v279 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v87, v32, v278, v41);
					v281 = cne_r(v279, splat(4294967295u32 as u32));
					v282 = and_r(v87, v281);
					v283 = any(&v282);
					if v283 {
						v286 = (cx.fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v288 = (cx.fp as u64).wrapping_add(35336);
						v289 = (((v288 as u64)) as *const u64).read_unaligned();
						v291 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v279));
						v294 = ld_u32((0u64.wrapping_add((v289 as u64))) as *const u8, ix_on(v282, v291), 1);
						core::ptr::copy((v278 as u64) as *const u8, (v286 as u64) as *mut u8, 48);
						v296 = (((v288 as u64)) as *const u64).read_unaligned();
						v297 = add_r(v291, splat(4u32 as u32));
						v300 = ld_u32((0u64.wrapping_add((v296 as u64))) as *const u8, ix_on(v282, v297), 1);
						v302 = cge_r(v294, v300);
						v303 = and_r(v282, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v85);
						v305 = orr_r(v84, v303);
						v306 = bic_r(v282, v305);
						v307 = any(&v306);
						if v307 {
							v316 = (cx.fp as u64).wrapping_add(40960);
							core::ptr::copy((v278 as u64) as *const u8, (v316 as u64) as *mut u8, 48);
							v318 = (((v316 as u64)) as *const u64).read_unaligned();
							v319 = (cx.fp as u64).wrapping_add(40984);
							v320 = (((v319 as u64)) as *const u32).read_unaligned();
							v321 = add_r(splat(v320 as u32), v279);
							v325 = ld_u32((0u64.wrapping_add((v318 as u64))) as *const u8, ix_on(v306, v321), 4);
							v326 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v294, v305, splat(v27 as u32), v86, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = i1de2f0cf0e26a9c4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v346, splat64(a0 as u64), a1, a2, v326, v330);
												v352 = ceq_r(v350, R([vdupq_n_u32(0); 2]));
												v353 = and_r(v346, v352);
												v354 = bic_r(v346, v353);
												v355 = bic_r(v354, v331);
												v356 = any(&v355);
												if v356 {
													v360 = lda_u64(add64(v326, splat64(600u64 as u64)), v355);
													v366 = lda_u32(add64(v326, add64(v360, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 2])))), v355);
													v367 = bsl_r(v355, v366, v332);
													v368 = i9ddd6cbc5fe32940(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v355, a0, a1, a2, v330, v367, a4, a5, v333);
													v369 = bsl_r(v355, v368, v333);
													if a3 {
														v379 = bsl_r(v355, v368, v334);
														v380 = orr_r(v331, v355);
														(v372, v373, v374, v375) = (v380, v367, v369, v379);
														break 'b48;
													} else {
														(v372, v373, v374, v375) = (v331, v367, v369, v334);
														break 'b48;
													}
												} else {
													(v372, v373, v374, v375) = (v331, v332, v333, v334);
													break 'b48;
												}
											}
											v376 = bic_r(v346, v372);
											v377 = any(&v376);
											if v377 {
												v383 = add_r(v330, splat(1u32 as u32));
												(v329, v330, v331, v332, v333, v334) = (v376, v383, v372, v373, v374, v375);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v372, v374, v375);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v86);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v84, v85, v86);
						break 'b23;
					}
				}
				v313 = bic_r(v87, v310);
				v314 = any(&v313);
				if v314 {
					'b39: {
						v386 = (cx.fp as u64).wrapping_add(35328);
						core::ptr::copy((v278 as u64) as *const u8, (v386 as u64) as *mut u8, 48);
						v388 = (cx.fp as u64).wrapping_add(35360);
						v389 = (((v388 as u64)) as *const u32).read_unaligned();
						v390 = (v389 <= 1u32);
						if v390 {
							v398 = v390;
							break 'b39;
						} else {
							v394 = (cx.fp as u64).wrapping_add(35364);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = (v395 == 2u32);
							v398 = v396;
							break 'b39;
						}
					}
					if ((!v398)) {
						v401 = bsl_r(v313, splat(0u32 as u32), v311);
						v60 = v401;
						break 'b5;
					} else {
						if v314 {
							'b62: {
								v404 = mul_r(splat(8u32 as u32), v41);
								v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v404, splat(2u32 as u32))));
								v410 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v313, v407), 1);
								v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v404, splat(3u32 as u32))));
								v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v313, v413), 1);
								v417 = ifc4dad2db516b890(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, a0, v410);
								v418 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v313, v48), 1);
								v422 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v418.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v423 = bic_r(v313, v422);
								v425 = bsl_r(v423, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v426 = i5f99c9ded75fc02d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, a0, a1);
								v427 = v425;
								v428 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, v278, v427, v426);
								v429 = sub_r(R([vdupq_n_u32(0); 2]), v427);
								v430 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v313, v278, v429, v426);
								v432 = ceq_r(v416, splat(4294967295u32 as u32));
								v433 = and_r(v313, v432);
								v434 = any(&v433);
								if v434 {
									v437 = ceq_r(v410, splat(4294967295u32 as u32));
									v440 = orr_r(v437, ceq_r(v430, R([vdupq_n_u32(0); 2])));
									v441 = and_r(v433, v440);
									v442 = bsl_r(v441, splat(0u32 as u32), v311);
									v443 = orr_r(v310, v441);
									v444 = bic_r(v433, v443);
									v445 = any(&v444);
									if v445 {
										v454 = fla((cx.fp as u64).wrapping_add(11776), 352);
										v455 = fla((cx.fp as u64).wrapping_add(23040), 352);
										i335f50c75d1c8a9e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v444, a0, v410);
										v457 = fla((cx.fp as u64).wrapping_add(52736), 352);
										cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v444, 352);
										cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v444, 352);
										v460 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v444, v454);
										(v463, v464, v465, v466, v467) = (v444, v460, v443, v312, v442);
										'l67: loop {
											'b85: {
												v468 = any(&v463);
												if v468 {
													v478 = cne_r(v464, splat(4294967295u32 as u32));
													v479 = and_r(v463, v478);
													v480 = any(&v479);
													if v480 {
														'b97: {
															v483 = ib1edf94ce543982e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v479, a0, a1, a2, v41, v410, v464);
															v484 = ceq_r(v483, R([vdupq_n_u32(0); 2]));
															v485 = v484;
															v486 = bic_r(v479, v485);
															v487 = any(&v486);
															if v487 {
																v490 = i06450f04101ea1d3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v486, a0, a1, a2, v41, v464, (-1i64 as i32));
																v492 = bsl_r(v486, ceq_r(v490, R([vdupq_n_u32(0); 2])), v484);
																v495 = v492;
																break 'b97;
															} else {
																v495 = v484;
																break 'b97;
															}
														}
														'b110: {
															v496 = v495;
															v497 = and_r(v479, v496);
															v498 = bic_r(v479, v497);
															v499 = bic_r(v498, v465);
															v500 = any(&v499);
															if v500 {
																v502 = i9ddd6cbc5fe32940(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v499, a0, a1, a2, v464, v429, a4, a5, v466);
																v503 = bsl_r(v499, v502, v466);
																if a3 {
																	v512 = bsl_r(v499, v502, v467);
																	v513 = orr_r(v465, v499);
																	(v506, v507, v508) = (v513, v503, v512);
																	break 'b110;
																} else {
																	(v506, v507, v508) = (v465, v503, v467);
																	break 'b110;
																}
															} else {
																(v506, v507, v508) = (v465, v466, v467);
																break 'b110;
															}
														}
														v509 = bic_r(v479, v506);
														v510 = any(&v509);
														if v510 {
															v516 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v509, v454);
															(v463, v464, v465, v466, v467) = (v509, v516, v506, v507, v508);
															continue 'l67;
														} else {
															(v470, v471, v472) = (v506, v507, v508);
															break 'b85;
														}
													} else {
														(v470, v471, v472) = (v465, v466, v467);
														break 'b85;
													}
												} else {
													(v470, v471, v472) = (v465, v466, v467);
													break 'b85;
												}
											}
											v473 = bic_r(v444, v470);
											v474 = bsl_r(v473, v471, v472);
											v475 = orr_r(v470, v473);
											(v448, v449, v450) = (v475, v471, v474);
											break 'b62;
										}
									} else {
										(v448, v449, v450) = (v443, v312, v442);
										break 'b62;
									}
								} else {
									(v448, v449, v450) = (v310, v312, v311);
									break 'b62;
								}
							}
							v451 = bic_r(v313, v448);
							v452 = any(&v451);
							if v452 {
								'b86: {
									v519 = v428;
									v520 = and_r(v451, v519);
									v521 = bic_r(v451, v519);
									v522 = any(&v520);
									if v522 {
										v525 = ifc4dad2db516b890(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v520, a0, v416);
										v528 = v525;
										break 'b86;
									} else {
										v528 = splat(v12 as u32);
										break 'b86;
									}
								}
								v529 = bsl_r(v521, v417, v528);
								(v531, v532, v533, v534, v535) = (v451, v417, v448, v449, v450);
								'l92: loop {
									'b105: {
										v536 = any(&v531);
										if v536 {
											v545 = clt_r(v532, v529);
											v546 = and_r(v531, v545);
											v547 = any(&v546);
											if v547 {
												'b119: {
													v550 = iafe2ef4ac468333a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v546, a0, v416, v532);
													v551 = ceq_r(v550, R([vdupq_n_u32(0); 2]));
													v552 = v551;
													v553 = bic_r(v546, v552);
													v554 = any(&v553);
													if v554 {
														v557 = ib1edf94ce543982e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v553, a0, a1, a2, v41, v416, v532);
														v559 = bsl_r(v553, ceq_r(v557, R([vdupq_n_u32(0); 2])), v551);
														v562 = v559;
														break 'b119;
													} else {
														v562 = v551;
														break 'b119;
													}
												}
												'b125: {
													v563 = v562;
													v564 = bic_r(v546, v563);
													v565 = any(&v564);
													if v565 {
														v567 = i06450f04101ea1d3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v564, a0, a1, a2, v41, v532, (1i64 as i32));
														v569 = bsl_r(v564, ceq_r(v567, R([vdupq_n_u32(0); 2])), v562);
														v572 = v569;
														break 'b125;
													} else {
														v572 = v562;
														break 'b125;
													}
												}
												'b135: {
													v573 = v572;
													v574 = and_r(v546, v573);
													v575 = bic_r(v546, v574);
													v576 = bic_r(v575, v533);
													v577 = any(&v576);
													if v577 {
														v579 = i9ddd6cbc5fe32940(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v576, a0, a1, a2, v532, v427, a4, a5, v534);
														v580 = bsl_r(v576, v579, v534);
														if a3 {
															v589 = bsl_r(v576, v579, v535);
															v590 = orr_r(v533, v576);
															(v583, v584, v585) = (v590, v580, v589);
															break 'b135;
														} else {
															(v583, v584, v585) = (v533, v580, v535);
															break 'b135;
														}
													} else {
														(v583, v584, v585) = (v533, v534, v535);
														break 'b135;
													}
												}
												v586 = bic_r(v546, v583);
												v587 = any(&v586);
												if v587 {
													v593 = add_r(v532, splat(1u32 as u32));
													(v531, v532, v533, v534, v535) = (v586, v593, v583, v584, v585);
													continue 'l92;
												} else {
													(v538, v539, v540) = (v583, v584, v585);
													break 'b105;
												}
											} else {
												(v538, v539, v540) = (v533, v534, v535);
												break 'b105;
											}
										} else {
											(v538, v539, v540) = (v533, v534, v535);
											break 'b105;
										}
									}
									v541 = bic_r(v451, v538);
									v542 = any(&v541);
									if v542 {
										v596 = ceq_r(v410, splat(4294967295u32 as u32));
										v599 = orr_r(v596, ceq_r(v430, R([vdupq_n_u32(0); 2])));
										v600 = and_r(v541, v599);
										v601 = bsl_r(v600, v539, v540);
										v602 = orr_r(v538, v600);
										v603 = bic_r(v541, v602);
										v604 = any(&v603);
										if v604 {
											(v609, v610) = (v603, v416);
											'l124: loop {
												'b132: {
													v611 = any(&v609);
													if v611 {
														v618 = cne_r(v610, splat(4294967295u32 as u32));
														v621 = and_r(v618, cne_r(v610, v410));
														v622 = and_r(v609, v621);
														v623 = any(&v622);
														if v623 {
															v626 = fla((cx.fp as u64).wrapping_add(12032), 80);
															i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v622, a0, v610);
															v628 = fla((cx.fp as u64).wrapping_add(44032), 80);
															cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v622, 80);
															v631 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v632 = bsl_r(v622, v631, v610);
															v633 = bic_r(v622, v602);
															(v609, v610) = (v633, v632);
															continue 'l124;
														} else {
															break 'b132;
														}
													} else {
														break 'b132;
													}
												}
												'b141: {
													v614 = ceq_r(v610, v410);
													v615 = and_r(v603, v614);
													v616 = any(&v615);
													if v616 {
														v636 = bsl_r(v615, v416, v610);
														(v645, v646, v647, v648, v649, v650) = (v615, v636, splat(v12 as u32), v602, v539, v601);
														'l140: loop {
															'b148: {
																v651 = any(&v645);
																if v651 {
																	v658 = cne_r(v646, v410);
																	v659 = and_r(v645, v658);
																	v660 = any(&v659);
																	if v660 {
																		v663 = fla((cx.fp as u64).wrapping_add(12032), 80);
																		v664 = fla((cx.fp as u64).wrapping_add(14592), 80);
																		i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v659, a0, v646);
																		v666 = fla((cx.fp as u64).wrapping_add(44032), 80);
																		cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v659, 80);
																		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v659, 80);
																		v670 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v671 = bsl_r(v659, v670, v647);
																		v672 = i656a630378dcdbc5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v659, v663);
																		(v675, v676, v677, v678, v679) = (v659, 0u32, v648, v649, v650);
																		'l150: loop {
																			'b160: {
																				v680 = any(&v675);
																				if v680 {
																					v689 = clt_r(splat(v676 as u32), v672);
																					v690 = and_r(v675, v689);
																					v691 = any(&v690);
																					if v691 {
																						'b166: {
																							v694 = i761d42dbbeed9da4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v690, a0, v663, splat(v676 as u32));
																							v695 = ceq_r(v694, splat(4294967295u32 as u32));
																							v697 = orr_r(v695, cge_r(v694, v417));
																							v698 = v697;
																							v699 = bic_r(v690, v698);
																							v700 = any(&v699);
																							if v700 {
																								v703 = iafe2ef4ac468333a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v699, a0, v671, v694);
																								v705 = bsl_r(v699, ceq_r(v703, R([vdupq_n_u32(0); 2])), v697);
																								v708 = v705;
																								break 'b166;
																							} else {
																								v708 = v697;
																								break 'b166;
																							}
																						}
																						'b172: {
																							v709 = v708;
																							v710 = bic_r(v690, v709);
																							v711 = any(&v710);
																							if v711 {
																								v713 = ib1edf94ce543982e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v710, a0, a1, a2, v41, v410, v694);
																								v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 2])), v708);
																								v718 = v715;
																								break 'b172;
																							} else {
																								v718 = v708;
																								break 'b172;
																							}
																						}
																						'b178: {
																							v719 = v718;
																							v720 = bic_r(v690, v719);
																							v721 = any(&v720);
																							if v721 {
																								v723 = i06450f04101ea1d3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v720, a0, a1, a2, v41, v694, (-1i64 as i32));
																								v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 2])), v718);
																								v728 = v725;
																								break 'b178;
																							} else {
																								v728 = v718;
																								break 'b178;
																							}
																						}
																						'b188: {
																							v729 = v728;
																							v730 = and_r(v690, v729);
																							v731 = bic_r(v690, v730);
																							v732 = bic_r(v731, v677);
																							v733 = any(&v732);
																							if v733 {
																								v735 = i9ddd6cbc5fe32940(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v732, a0, a1, a2, v694, v429, a4, a5, v678);
																								v736 = bsl_r(v732, v735, v678);
																								if a3 {
																									v745 = bsl_r(v732, v735, v679);
																									v746 = orr_r(v677, v732);
																									(v739, v740, v741) = (v746, v736, v745);
																									break 'b188;
																								} else {
																									(v739, v740, v741) = (v677, v736, v679);
																									break 'b188;
																								}
																							} else {
																								(v739, v740, v741) = (v677, v678, v679);
																								break 'b188;
																							}
																						}
																						v742 = bic_r(v690, v739);
																						v743 = any(&v742);
																						if v743 {
																							v749 = v676.wrapping_add(1u32);
																							(v675, v676, v677, v678, v679) = (v742, v749, v739, v740, v741);
																							continue 'l150;
																						} else {
																							(v682, v683, v684) = (v739, v740, v741);
																							break 'b160;
																						}
																					} else {
																						(v682, v683, v684) = (v677, v678, v679);
																						break 'b160;
																					}
																				} else {
																					(v682, v683, v684) = (v677, v678, v679);
																					break 'b160;
																				}
																			}
																			v685 = bic_r(v659, v682);
																			v686 = bsl_r(v685, v671, v646);
																			(v645, v646, v647, v648, v649, v650) = (v685, v686, v671, v682, v683, v684);
																			continue 'l140;
																		}
																	} else {
																		break 'b148;
																	}
																} else {
																	break 'b148;
																}
															}
															v653 = bic_r(v615, v648);
															v654 = bsl_r(v653, v649, v650);
															v655 = orr_r(v648, v653);
															(v639, v640, v641) = (v655, v649, v654);
															break 'b141;
														}
													} else {
														(v639, v640, v641) = (v602, v539, v601);
														break 'b141;
													}
												}
												v642 = bic_r(v603, v639);
												v643 = any(&v642);
												if v643 {
													(v754, v755, v756, v757, v758) = (v642, 0u32, v639, v640, v641);
													'l149: loop {
														'b157: {
															v759 = any(&v754);
															if v759 {
																v768 = clt_r(splat(v755 as u32), v417);
																v769 = and_r(v754, v768);
																v770 = any(&v769);
																if v770 {
																	'b165: {
																		v773 = i34f5d73792292ea8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v769, a0, v410, v755);
																		v774 = ceq_r(v773, R([vdupq_n_u32(0); 2]));
																		v775 = v774;
																		v776 = bic_r(v769, v775);
																		v777 = any(&v776);
																		if v777 {
																			v780 = i34f5d73792292ea8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v776, a0, v416, v755);
																			v781 = bsl_r(v776, v780, v774);
																			v784 = v781;
																			break 'b165;
																		} else {
																			v784 = v774;
																			break 'b165;
																		}
																	}
																	'b171: {
																		v785 = v784;
																		v786 = bic_r(v769, v785);
																		v787 = any(&v786);
																		if v787 {
																			v789 = i20f144927420f3e6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v786, a0, a1, a2, v41, v410, v755);
																			v791 = bsl_r(v786, ceq_r(v789, R([vdupq_n_u32(0); 2])), v784);
																			v794 = v791;
																			break 'b171;
																		} else {
																			v794 = v784;
																			break 'b171;
																		}
																	}
																	'b177: {
																		v795 = v794;
																		v796 = bic_r(v769, v795);
																		v797 = any(&v796);
																		if v797 {
																			v799 = ifeaf30a2e6d695c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, a2, v41, v755, (-1i64 as i32));
																			v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 2])), v794);
																			v804 = v801;
																			break 'b177;
																		} else {
																			v804 = v794;
																			break 'b177;
																		}
																	}
																	'b185: {
																		v805 = v804;
																		v806 = and_r(v769, v805);
																		v807 = bic_r(v769, v806);
																		v808 = bic_r(v807, v756);
																		v809 = any(&v808);
																		if v809 {
																			v811 = i9ddd6cbc5fe32940(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v808, a0, a1, a2, splat(v755 as u32), v429, a4, a5, v757);
																			v812 = bsl_r(v808, v811, v757);
																			if a3 {
																				v821 = bsl_r(v808, v811, v758);
																				v822 = orr_r(v756, v808);
																				(v815, v816, v817) = (v822, v812, v821);
																				break 'b185;
																			} else {
																				(v815, v816, v817) = (v756, v812, v758);
																				break 'b185;
																			}
																		} else {
																			(v815, v816, v817) = (v756, v757, v758);
																			break 'b185;
																		}
																	}
																	v818 = bic_r(v769, v815);
																	v819 = any(&v818);
																	if v819 {
																		v825 = v755.wrapping_add(1u32);
																		(v754, v755, v756, v757, v758) = (v818, v825, v815, v816, v817);
																		continue 'l149;
																	} else {
																		(v761, v762, v763) = (v815, v816, v817);
																		break 'b157;
																	}
																} else {
																	(v761, v762, v763) = (v756, v757, v758);
																	break 'b157;
																}
															} else {
																(v761, v762, v763) = (v756, v757, v758);
																break 'b157;
															}
														}
														v764 = bic_r(v642, v761);
														v765 = bsl_r(v764, v762, v763);
														v60 = v765;
														break 'b5;
													}
												} else {
													v60 = v641;
													break 'b5;
												}
											}
										} else {
											v60 = v601;
											break 'b5;
										}
									} else {
										v60 = v540;
										break 'b5;
									}
								}
							} else {
								v60 = v450;
								break 'b5;
							}
						} else {
							v60 = v311;
							break 'b5;
						}
					}
				} else {
					v60 = v311;
					break 'b5;
				}
			} else {
				v60 = v85;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

