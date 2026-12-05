//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_place_items_inner`, called.
pub(super) unsafe fn i23b01fcef120627d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = i71801815fada7642(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `clif_rows_put`, called.
pub(super) unsafe fn i23dfe68ff4a6ff33(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = iaa7767e12afeefe0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = id3e485e8e09edaad(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<2, 4>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 2]));
					i7ac77141bffd6e73(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, a0, v49, cat_w(v48, R([vdupq_n_u32(0); 2])));
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					i2bb844104b8b3e91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v41, a0, cat_w(v34, R([vdupq_n_u32(0); 2])), a4);
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = icb7e95ba78b789f0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), 1u32);
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `order_open`'s chunk of every lane.
pub(super) unsafe fn i23e0fa4237b3fce8(cx: Cx) {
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
	icfbd2a8d2735bc7b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_held_before`, called.
#[inline]
pub(super) unsafe fn i23e1e47ddea64531(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i9403d3eaf5ab5293(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `own_alive`, called.
pub(super) unsafe fn i243469d0ca89aa6d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn i2465ebcbfcd3bac8(cx: Cx) {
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
	id284c10af258a16e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_count_inner`, called.
pub(super) unsafe fn i2495e446a2bd96b6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<4>;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v219: u64;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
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
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v123 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v129);
				v132 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v132);
				v135 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v80 as u64)) as *const u32).read_unaligned();
				v137 = i67eda304513c985d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v130, v133, v124, v91, v136, v135);
				v138 = v124.wrapping_add(324u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v91), splat(3u32 as u32))));
				v145 = add64(splat64(v124 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
				v146 = cne_r(v137, splat(4294967295u32 as u32));
				v148 = and_r(v146, cne_r(v137, splat(4294967294u32 as u32)));
				v150 = and_r(v148, cne_r(v137, splat(4294967293u32 as u32)));
				v153 = and_r(v150, cne_r(v137, splat(4294967292u32 as u32)));
				v154 = bic_r(v110, v153);
				{ let i = words2(v143); stj_u32(v110, bsl_r(v154, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v158 = ceq_r(v137, splat(4294967294u32 as u32));
				v159 = and_r(v110, v158);
				v160 = bic_r(v110, v158);
				v161 = any(&v159);
				if v161 {
					v164 = fla((cx.fp as u64).wrapping_add(21504), 48);
					v166 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v166);
					v168 = fla((cx.fp as u64).wrapping_add(23040), 48);
					if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v127, v167, 5u32, v135, 2u32);
					v170 = (cx.fp as u64).wrapping_add(28672);
					cpy(at((cx.fp as u64).wrapping_add(23040), iota(0), 48), [(v170 as u64); 8], &v159, 48);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23040), &v159, 48);
					v173 = v127.wrapping_add(448u64);
					v174 = (((v138 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v91), splat(1u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v159, v178), 1);
					v184 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v181), splat(2u32 as u32)));
					v186 = add64(splat64(v173 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
					v187 = i4bfaf99e9059c65d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v130, v133, v164, v124, v91);
					{ let a = at(0u64.wrapping_add((v173 as u64)), v184, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v187)))); let ys = [0; 8]; let b = bits(&v159); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v193 = any(&v160);
			if v193 {
				'b18: {
					v196 = ceq_r(v137, splat(4294967293u32 as u32));
					v197 = and_r(v160, v196);
					v198 = bic_r(v160, v196);
					v199 = any(&v197);
					if v199 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v197); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v204 = v88.wrapping_add(360u64);
						(((v204 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v209 = any(&v198);
				if v209 {
					v212 = ceq_r(v137, splat(4294967292u32 as u32));
					v213 = and_r(v198, v212);
					v214 = any(&v213);
					if v214 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v219 = v88.wrapping_add(360u64);
						(((v219 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
		} else {
			return ;
		}
	}
}

/// `anti_rows_clear_items_n`, called.
pub(super) unsafe fn i2497cebae41db9e4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `house_hash_inner`, called.
pub(super) unsafe fn i24ba5784a6818caa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v198: u32;
	let mut v201: u32;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v215: u64;
	let mut v217: R<2>;
	let mut v219: u32;
	let mut v226: u32;
	let mut v234: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v7, v111);
		v113 = bic_r(v7, v112);
		v114 = any(&v113);
		if v114 {
			'b13: {
				v125 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::copy((v66 as u64) as *const u8, (v125 as u64) as *mut u8, 176);
				v128 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, v125, v128);
				v130 = (((v83 as u64)) as *const u64).read_unaligned();
				v132 = v129.wrapping_add(((v130 as u64)));
				v134 = (((v132.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v132.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v134 < v136)) {
					v142 = v134;
					break 'b13;
				} else {
					v142 = v136;
					break 'b13;
				}
			}
			v144 = cge_r(v94, splat(v142 as u32));
			v145 = and_r(v113, v144);
			v146 = orr_r(v112, v145);
			v147 = bic_r(v113, v146);
			v148 = any(&v147);
			if v148 {
				v150 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 0u32);
				v152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, (lo::<2, 4>(v150)));
				v153 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 1u32);
				v154 = lo::<2, 4>(v153);
				v155 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 2u32);
				v156 = lo::<2, 4>(v155);
				v157 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v147, 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v160 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v162 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v164 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v166 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v168 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v170 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v172 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v176 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v156, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v179, v180) = (v147, 0u32);
				'l16: loop {
					'b21: {
						v181 = any(&v179);
						if v181 {
							v188 = clt_r(splat(v180 as u32), v176);
							v189 = and_r(v179, v188);
							v190 = any(&v189);
							if v190 {
								ia766dfa6543051d1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v189, v157, v152, v154, v156, v180);
								v194 = bic_r(v189, v146);
								v195 = any(&v194);
								if v195 {
									v198 = v180.wrapping_add(1u32);
									(v179, v180) = (v194, v198);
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
					v184 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, v184);
					if v148 {
						v201 = 0u32;
						'l26: loop {
							'b30: {
								if v148 {
									v206 = 0u32;
									'l29: loop {
										v208 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v94));
										v209 = 4u32.wrapping_mul(v201);
										v211 = add_r(add_r(v208, splat(v209 as u32)), splat(v206 as u32));
										v213 = add64(splat64(v185 as u64), cat_w(v211, R([vdupq_n_u32(0); 2])));
										v215 = ((v201 as u64)).wrapping_mul(4u64);
										v217 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v215 as u64))) as *const u8, iota(0), 32);
										v219 = 24u32.wrapping_sub(8u32.wrapping_mul(v206));
										{ let i = words2(v211); stj_u8(v147, and_r(R(core::array::from_fn(|r| vshlq_u32(v217.0[r], vdupq_n_s32(-(((v219 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v148 {
											v226 = v206.wrapping_add(1u32);
											if v148 {
												if ((v226 < 4u32)) {
													v206 = v226;
													continue 'l29;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							}
							if v148 {
								v234 = v201.wrapping_add(1u32);
								if v148 {
									if ((v234 < 8u32)) {
										v201 = v234;
										continue 'l26;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_live`, called.
pub(super) unsafe fn i24bff4f461de868d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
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
		v5 = i5ae6047e3b9e4f1a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = id5d25765f4c5a288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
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

/// `clif_rel_group_row`, called.
pub(super) unsafe fn i24d849eb74a6d362(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i2d9f23d9decfe8ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `clif_f17_number`, called.
pub(super) unsafe fn i25455b9a99609644(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `by_cols`, called.
pub(super) unsafe fn i2570bdf39a9f39b6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(0), 104);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((cx.fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((cx.fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32(((cx.fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `wv_xvalue`, called.
pub(super) unsafe fn i257d1f383f33ea17(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: u32;
	let mut v11: R<2>;
	let mut v21: i64;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0i64;
		v24 = and_r(a2, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v33 = lda_u32(add64(v31, splat64(324u64 as u64)), v1);
		v40 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v41 = i4e8da22a275a41d1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v40, v24);
		v42 = add64(a0, splat64(184u64 as u64));
		v43 = lda_u64(v42, v1);
		v44 = lda_u64(v27, v1);
		v48 = lda_u32(add64(v44, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v49 = icd1b4a45ea93928b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v43, v48);
		v50 = lda_u64(v27, v1);
		v52 = cat_w(add_r(v41, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v54 = lda_u32(add64(v50, v52), v1);
		v58 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v59 = and_r(v1, v58);
		v60 = bic_r(v1, v58);
		v61 = any(&v59);
		if v61 {
			v63 = lda_u64(v42, v59);
			v65 = ib1a182188d766888(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v59, v63, add64(a0, splat64(200u64 as u64)), v49);
			v68 = v65;
			break 'b3;
		} else {
			v68 = splat(v6 as u32);
			break 'b3;
		}
	}
	'b6: {
		v69 = bsl_r(v60, splat(4294967295u32 as u32), v68);
		v71 = cne_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v1, v71);
		v73 = any(&v72);
		if v73 {
			v75 = add64(a0, splat64(200u64 as u64));
			v76 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v75), &v72, 48);
			v78 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v79 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v80 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v85 = lda_u32(add64(v78, mul64(cat_w(add_r(v80, v69), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v72);
			v86 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v85);
			v87 = lda_u64(v29, v72);
			v88 = lda_u64(v29, v72);
			v89 = add_r(splat(4u32 as u32), v24);
			v91 = lda_u32(add64(v88, splat64(324u64 as u64)), v72);
			v98 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v91, a1), v89))), R([vdupq_n_u32(0); 2]))), v72);
			v99 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v72, v86, v98, v26);
			(v102, v103) = (v72, v99);
			break 'b6;
		} else {
			(v102, v103) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v104 = bic_r(v1, v102);
		v105 = any(&v104);
		if v105 {
			'b12: {
				v107 = lda_u64(v29, v104);
				v108 = lda_u64(v29, v104);
				v110 = lda_u32(add64(v108, splat64(324u64 as u64)), v104);
				v117 = lda_u32(add64(v107, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v104);
				v118 = v117;
				v119 = lda_u64(v27, v104);
				v121 = lda_u32(add64(v119, v52), v104);
				v124 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v125 = v124;
				v126 = and_r(v104, v125);
				v127 = any(&v126);
				if v127 {
					v132 = lda_u64(v27, v126);
					v134 = lda_u32(add64(v132, v52), v126);
					v138 = bsl_r(v126, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v124);
					v141 = v138;
					break 'b12;
				} else {
					v141 = v124;
					break 'b12;
				}
			}
			'b15: {
				v142 = v141;
				v143 = and_r(v104, v142);
				v145 = bsl_r(v143, sub_r(R([vdupq_n_u32(0); 2]), v118), v118);
				v146 = lda_u64(v29, v104);
				v147 = lda_u64(v29, v104);
				v148 = add_r(splat(4u32 as u32), v24);
				v150 = lda_u32(add64(v147, splat64(324u64 as u64)), v104);
				v157 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v150, a1), v148))), R([vdupq_n_u32(0); 2]))), v104);
				v158 = lda_u64(v42, v104);
				v159 = add64(a0, splat64(200u64 as u64));
				v160 = i5fdac72b9dac3b89(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v104, v158, v159, v49);
				v162 = cne_r(and_r(v157, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v165 = and_r(v162, cne_r(v160, splat(4294967295u32 as u32)));
				v166 = and_r(v104, v165);
				v167 = any(&v166);
				if v167 {
					v169 = i4d32b9aeff13d4c1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v166, a0, v159, v160, v157, v26);
					v170 = bsl_w(v166, v169, v103);
					v171 = orr_r(v102, v166);
					(v174, v175) = (v171, v170);
					break 'b15;
				} else {
					(v174, v175) = (v102, v103);
					break 'b15;
				}
			}
			v176 = bic_r(v104, v174);
			v177 = any(&v176);
			if v177 {
				v179 = lda_u64(v27, v176);
				v181 = lda_u32(add64(v179, v52), v176);
				v184 = i6f92e978cde54388(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, a1, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v145);
				v185 = lda_u64(v42, v176);
				v186 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, v185, v49, v184, v157, v26);
				v187 = bsl_w(v176, v186, v175);
				v130 = v187;
				break 'b11;
			} else {
				v130 = v175;
				break 'b11;
			}
		} else {
			v130 = v103;
			break 'b11;
		}
	}
	return v130;
}

/// `wv_owner`, called.
pub(super) unsafe fn i2598ec7b571f82f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn i262dd346a61d95c6(cx: Cx) {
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
	i3cb934928daa12fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe fn i268c578ee00e9473(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v46: u32;
	let mut v60: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v125: R<2>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v138: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v142: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v139: R<2>;
	let mut v160: u32;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v179: u32;
	let mut v180: R<2>;
	let mut v181: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v425: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: i64;
	let mut v435: i64;
	let mut v433: i64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v437: u64;
	let mut v439: R<2>;
	let mut v442: u64;
	let mut v445: u64;
	let mut v241: u32;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v242: R<4>;
	let mut v244: u64;
	let mut v245: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: R<4>;
	let mut v320: u32;
	let mut v260: u32;
	let mut v268: u32;
	let mut v321: bool;
	let mut v270: u64;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v281: u32;
	let mut v282: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v287: u32;
	let mut v295: u32;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: u32;
	let mut v297: u64;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v344: R<4>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v403: R<2>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v310: u32;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v417: u32;
	v14 = k;
	v46 = 0u32;
	v60 = false;
	v66 = 0i32;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(8704);
	v74 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v99 = a29.wrapping_sub(v83);
			v101 = ceq_r(a30, splat(0u32 as u32));
			v102 = and_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v105 = a27.wrapping_add(0u64);
					v110 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = (v99 >= v110);
					if v111 {
						v125 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v122 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v123 = (v122 != 0u32);
							if v123 {
								v138 = splat(if v123 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v134 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v136 = bsl_r(v102, splat(if ((v134 != 0u32)) { u32::MAX } else { 0 }), splat(if v123 { u32::MAX } else { 0 }));
								v138 = v136;
								break 'b13;
							}
						}
						v139 = bsl_r(v102, v138, splat(if v111 { u32::MAX } else { 0 }));
						v125 = v139;
						break 'b8;
					}
				}
				v126 = v125;
				v127 = bic_r(v102, v126);
				v129 = (words2(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 7] as u32);
				(((v105 as u64)) as *mut u32).write_unaligned(v129);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v117 = (v116 != 0u32);
		if v117 {
			return ;
		} else {
			'b16: {
				v142 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v90 as u64) as *const u8, (v142 as u64) as *mut u8, 24);
				v145 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v73, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v73, v148);
				v150 = (((v142 as u64)) as *const u64).read_unaligned();
				v151 = (v150 as u32);
				v153 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v155 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v153 < v155)) {
					v160 = v153;
					break 'b16;
				} else {
					v160 = v155;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v160)) {
					(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (0u32, splat(v66 as u32), splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), 4294967295u32, splat(v46 as u32), 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v173 = add_r(splat(v163 as u32), a30);
							v174 = clt_r(v173, splat(v160 as u32));
							v175 = v174;
							v176 = and_r(v14, v175);
							v177 = any(&v176);
							if v177 {
								v192 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v193 = mul_r(splat(4u32 as u32), v173);
								v198 = ld_u32((0u64.wrapping_add((v192 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v176, v193), 1);
								v199 = bsl_r(v176, v198, v164);
								v201 = bsl_r(v176, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v199.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
								(v204, v205) = (v201, v199);
								break 'b25;
							} else {
								(v204, v205) = (v174, v164);
								break 'b25;
							}
						}
						'b33: {
							v206 = v204;
							v207 = and_r(v14, v206);
							v208 = any(&v207);
							if v208 {
								'b35: {
									v210 = (cx.fp as u64).wrapping_add(21004);
									v211 = (((v210 as u64)) as *const u32).read_unaligned();
									v212 = fla((cx.fp as u64).wrapping_add(24064), 12);
									v213 = fla((cx.fp as u64).wrapping_add(27648), 176);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v73 as u64); 8], &v207, 176);
									if v208 {
										v241 = 0u32;
										'l34: loop {
											v242 = fla((cx.fp as u64).wrapping_add(34560), 32);
											v244 = ((v241 as u64)).wrapping_mul(8u64);
											v245 = add64(v242, splat64(v244 as u64));
											v247 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v211.wrapping_add(v241));
											{ let i = words2(iota(0)); stj_u64(v207, v247, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v244 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v260 = v241.wrapping_add(1u32);
												if v208 {
													if ((v260 < 4u32)) {
														v241 = v260;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v250 = fla((cx.fp as u64).wrapping_add(34560), 32);
									v251 = i27be14eb40c6aa2b(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, splat(v151 as u32), v250, v212);
									v252 = bsl_r(v207, v251, splat(if false { u32::MAX } else { 0 }));
									v253 = (cx.fp as u64).wrapping_add(21008);
									v254 = (((v253 as u64)) as *const u32).read_unaligned();
									v255 = fla((cx.fp as u64).wrapping_add(24576), 12);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v73 as u64); 8], &v207, 176);
									if v208 {
										v268 = 0u32;
										'l45: loop {
											v270 = ((v268 as u64)).wrapping_mul(8u64);
											v271 = add64(v250, splat64(v270 as u64));
											v273 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v254.wrapping_add(v268));
											{ let i = words2(iota(0)); stj_u64(v207, v273, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v270 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v287 = v268.wrapping_add(1u32);
												if v208 {
													if ((v287 < 4u32)) {
														v268 = v287;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v276 = i27be14eb40c6aa2b(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, splat(v151 as u32), v250, v255);
									v277 = bsl_r(v207, v276, v165);
									v279 = bsl_r(v207, and_r(v277, v252), splat(if false { u32::MAX } else { 0 }));
									v280 = (cx.fp as u64).wrapping_add(21012);
									v281 = (((v280 as u64)) as *const u32).read_unaligned();
									v282 = fla((cx.fp as u64).wrapping_add(25088), 12);
									cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v73 as u64); 8], &v207, 176);
									if v208 {
										v295 = 0u32;
										'l58: loop {
											v297 = ((v295 as u64)).wrapping_mul(8u64);
											v298 = add64(v250, splat64(v297 as u64));
											v300 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v281.wrapping_add(v295));
											{ let i = words2(iota(0)); stj_u64(v207, v300, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v297 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v310 = v295.wrapping_add(1u32);
												if v208 {
													if ((v310 < 4u32)) {
														v295 = v310;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v303 = i27be14eb40c6aa2b(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, splat(v151 as u32), v250, v282);
								v304 = bsl_r(v207, v303, v166);
								v306 = bsl_r(v207, and_r(v304, v279), splat(if false { u32::MAX } else { 0 }));
								(v217, v218, v219) = (v306, v277, v304);
								break 'b33;
							} else {
								(v217, v218, v219) = (splat(if false { u32::MAX } else { 0 }), v165, v166);
								break 'b33;
							}
						}
						'b42: {
							v220 = fla((cx.fp as u64).wrapping_add(26112), 8);
							v221 = v217;
							v222 = and_r(v14, v221);
							v223 = bic_r(v14, v221);
							v225 = bsl_r(v223, splat(0u32 as u32), bsl_r(v222, splat(1u32 as u32), v167));
							v226 = fla((cx.fp as u64).wrapping_add(26368), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v225, a30, a31, a27);
							v228 = fla((cx.fp as u64).wrapping_add(30720), 8);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(26368), &v14, 8);
							v233 = and_r(v204, ceq_r(v217, R([vdupq_n_u32(0); 2])));
							v234 = and_r(v14, v233);
							v235 = bic_r(v14, v233);
							v237 = bsl_r(v235, splat(4294967295u32 as u32), bsl_r(v234, v173, v168));
							v238 = i09e28a0238e744e1(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v237, a30, a31, a27);
							if ((v238 < v169)) {
								v320 = v238;
								break 'b42;
							} else {
								v320 = v169;
								break 'b42;
							}
						}
						'b55: {
							v321 = any(&v222);
							if v321 {
								v323 = fla((cx.fp as u64).wrapping_add(25096), 12);
								v324 = ld_u32(((cx.fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v326 = bsl_r(v222, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32(-3)))), v170);
								v329 = v326;
								break 'b55;
							} else {
								v329 = v170;
								break 'b55;
							}
						}
						'b66: {
							v330 = bsl_r(v223, splat(0u32 as u32), v329);
							v331 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v330, a30, a31, a27);
							v332 = v171.wrapping_add(v331);
							if v321 {
								v334 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v336 = mul_r(splat(8u32 as u32), add_r(v172, v334));
								v339 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(0u32 as u32))));
								v341 = add64(splat64(v149 as u64), cat_w(v339, R([vdupq_n_u32(0); 2])));
								v342 = (cx.fp as u64).wrapping_add(21000);
								v343 = (((v342 as u64)) as *const u32).read_unaligned();
								v344 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v222, v146, v173, v343);
								{ let i = words2(v339); stj_u64(v222, v344, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(1u32 as u32))));
								v351 = add64(splat64(v149 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((cx.fp as u64).wrapping_add(24064), 12);
								v353 = ld_u32(((cx.fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words2(v349); stj_u64(v222, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(2u32 as u32))));
								v360 = add64(splat64(v149 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((cx.fp as u64).wrapping_add(24576), 12);
								v362 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words2(v358); stj_u64(v222, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(3u32 as u32))));
								v369 = add64(splat64(v149 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((cx.fp as u64).wrapping_add(25088), 12);
								v371 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words2(v367); stj_u64(v222, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(4u32 as u32))));
								v378 = add64(splat64(v149 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((cx.fp as u64).wrapping_add(24068), 12);
								v380 = ld_u32(((cx.fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words2(v376); stj_u64(v222, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(5u32 as u32))));
								v387 = add64(splat64(v149 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((cx.fp as u64).wrapping_add(24072), 12);
								v389 = ld_u32(((cx.fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words2(v385); stj_u64(v222, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v394 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(6u32 as u32))));
								v396 = add64(splat64(v149 as u64), cat_w(v394, R([vdupq_n_u32(0); 2])));
								v397 = fla((cx.fp as u64).wrapping_add(24580), 12);
								v398 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words2(v394); stj_u64(v222, cat_w(v398, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v403 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(7u32 as u32))));
								v405 = add64(splat64(v149 as u64), cat_w(v403, R([vdupq_n_u32(0); 2])));
								v406 = fla((cx.fp as u64).wrapping_add(24584), 12);
								v407 = ld_u32(((cx.fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words2(v403); stj_u64(v222, cat_w(v407, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v412 = fla((cx.fp as u64).wrapping_add(26116), 8);
						v413 = ld_u32(((cx.fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v414 = add_r(v172, v413);
						v415 = any(&v14);
						if v415 {
							v417 = v163.wrapping_add(a31);
							if v415 {
								if ((v417 < v160)) {
									(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (v417, v205, v218, v219, v225, v237, v320, v330, v332, v414);
									continue 'l19;
								} else {
									(v179, v180, v181) = (v320, v414, v332);
									break 'b20;
								}
							} else {
								(v179, v180, v181) = (v320, v414, v332);
								break 'b20;
							}
						} else {
							(v179, v180, v181) = (v320, v414, v332);
							break 'b20;
						}
					}
				} else {
					(v179, v180, v181) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v184 = cne_r(a30, splat(0u32 as u32));
			v185 = and_r(v14, v184);
			v186 = bic_r(v14, v185);
			v187 = any(&v186);
			if v187 {
				'b30: {
					v425 = v149.wrapping_add(336u64);
					if ((v179 != 4294967295u32)) {
						v429 = (cx.fp as u64).wrapping_add(21000);
						v430 = (((v429 as u64)) as *const u32).read_unaligned();
						v431 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, v146, v179, v430);
						v435 = v431;
						break 'b30;
					} else {
						v433 = (9223372036854775808u64 as i64);
						v435 = v433;
						break 'b30;
					}
				}
				(((v425 as u64)) as *mut i64).write_unaligned(v435);
				v437 = v149.wrapping_add(320u64);
				v439 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v180));
				(((v437 as u64)) as *mut u64).write_unaligned((l64(cat_w(v439, R([vdupq_n_u32(0); 2])))[last(&v186)] as u64));
				v442 = v149.wrapping_add(328u64);
				(((v442 as u64)) as *mut u64).write_unaligned((l64(cat_w(v180, R([vdupq_n_u32(0); 2])))[last(&v186)] as u64));
				v445 = v149.wrapping_add(344u64);
				(((v445 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
				(((v98.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v439)[last(&v186)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_rel_group`, called.
pub(super) unsafe fn i26df07c3fba1f1ee(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `phase_gone`, called.
pub(super) unsafe fn i26eb3ef29c44d118(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v75: R<2>;
	'b3: {
		v2 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v20;
			break 'b3;
		} else {
			v31 = v18;
			break 'b3;
		}
	}
	v33 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a3));
	v36 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v2, v33), 1);
	v37 = mul_r(splat(4u32 as u32), v36);
	v38 = add_r(splat(v22 as u32), v37);
	v41 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla((cx.fp as u64).wrapping_add(10240), 24);
	i5ac39dfeba88f07c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v41);
	v44 = fla((cx.fp as u64).wrapping_add(14848), 24);
	cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v52 = sub_r(a3, v47);
	v54 = cge_r(v52, v49);
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		v59 = a2.wrapping_add(352u64);
		v60 = (((v59 as u64)) as *const u64).read_unaligned();
		v61 = (v60 as u32);
		v62 = add_r(v51, v52);
		v63 = i3950367229032421(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, splat64(a0 as u64), splat64(a1 as u64), v47);
		v64 = v61.wrapping_add(40u32);
		v66 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v56, a2, v64, v62, 0u32, v63);
		v67 = (((v59 as u64)) as *const u64).read_unaligned();
		v68 = (v67 as u32);
		v69 = add_r(splat(v24 as u32), v37);
		v72 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v56, v69), 1);
		v73 = v68.wrapping_add(40u32);
		v75 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v56, a2, v73, v62, 1u32, cat_w(v72, R([vdupq_n_u32(0); 2])));
		return ;
	} else {
		return ;
	}
}

/// `cache_index_room`, called.
pub(super) unsafe fn i275aaaae5514b05e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn i2785865793c0d6fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = (cx.fp as u64).wrapping_add(19968);
			v109 = (cx.fp as u64).wrapping_add(26624);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v63, v66, false);
			v111 = (cx.fp as u64).wrapping_add(75776);
			core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
			core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
			v115 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v116 = (cx.fp as u64).wrapping_add(33280);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v118);
			v120 = (cx.fp as u64).wrapping_add(35328);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v119, v115);
			v122 = (cx.fp as u64).wrapping_add(59392);
			core::ptr::copy((v122 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
			core::ptr::copy((v120 as u64) as *const u8, (v116 as u64) as *mut u8, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v125);
			v127 = (cx.fp as u64).wrapping_add(37632);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v129);
			v131 = (cx.fp as u64).wrapping_add(56320);
			core::ptr::copy((v116 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
			v133 = (((v131 as u64)) as *const u64).read_unaligned();
			v135 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v136 = (cx.fp as u64).wrapping_add(40960);
			if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v130, v108, v135);
			v138 = (cx.fp as u64).wrapping_add(81920);
			core::ptr::copy((v138 as u64) as *const u8, (v136 as u64) as *mut u8, 104);
			core::ptr::copy((v136 as u64) as *const u8, (v127 as u64) as *mut u8, 104);
			v141 = (cx.fp as u64).wrapping_add(44288);
			ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v108, v116, v126, v127);
			v143 = (cx.fp as u64).wrapping_add(87552);
			core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 352);
			i2cc7cf728d29645e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i27a3046ee74f8e88(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i05bd9c4731abc54f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icfaf35bd4319cd16(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `blob_find`, called.
pub(super) unsafe fn i27be14eb40c6aa2b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v41: R<2>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i8aae7c398d4a61f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v89 = lda_u64(add64(a2, splat64((((v53 as u64)).wrapping_mul(8u64)) as u64)), v76);
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 2]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<2, 4>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<2, 4>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								sta_u32(v116, v65, (lo::<2, 4>(v121)));
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `merge_enckeys`'s chunk of every lane.
pub(super) unsafe fn i286063b9a0da039f(cx: Cx) {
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
	ie02ebfb1b44b4e4b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_probe_items`'s chunk of every lane.
pub(super) unsafe fn i2864e019bd77eb49(cx: Cx) {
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
	if9f6948605b9afae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_present`, called.
pub(super) unsafe fn i28808098c1728b4b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v63: R<2>;
	let mut v67: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<4>;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v98: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	'b3: {
		v3 = k;
		v32 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
		v33 = sub_r(v32, splat(1u32 as u32));
		v35 = lda_u32(add64(a2, splat64(44u64 as u64)), v3);
		v36 = ceq_r(v35, splat(4u32 as u32));
		v37 = v36;
		v38 = and_r(v3, v37);
		v40 = lda_u32(add64(a2, splat64(36u64 as u64)), v38);
		v42 = and_r(v36, ceq_r(v40, splat(1u32 as u32)));
		v43 = v42;
		v44 = and_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			v47 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v44, a0, a1, a3, a5, a6, v33);
			v49 = lda_u32(add64(a2, splat64(40u64 as u64)), v44);
			v52 = bsl_r(v44, ge64s(v47, cat_w(v49, R([vdupq_n_u32(0); 2]))), v42);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v42;
			break 'b3;
		}
	}
	'b7: {
		v56 = v55;
		v57 = and_r(v3, v56);
		v58 = bic_r(v3, v57);
		v59 = any(&v58);
		if v59 {
			(v65, v66) = (v58, 0u32);
			'l6: loop {
				'b12: {
					v67 = any(&v65);
					if v67 {
						v83 = clt_r(splat(v66 as u32), v33);
						v84 = and_r(v65, v83);
						v85 = any(&v84);
						if v85 {
							v88 = fla((cx.fp as u64).wrapping_add(8960), 128);
							v90 = ((v66 as u64)).wrapping_mul(8u64);
							v91 = add64(v88, splat64(v90 as u64));
							v92 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v84, a0, a1, a3, a5, a6, splat(v66 as u32));
							{ let i = words2(iota(0)); stj_u64(v84, v92, |j| (((cx.fp as u64).wrapping_add(8960).wrapping_add((v90 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
							v94 = bic_r(v84, v57);
							v95 = any(&v94);
							if v95 {
								v98 = v66.wrapping_add(1u32);
								(v65, v66) = (v94, v98);
								continue 'l6;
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
				v69 = fla((cx.fp as u64).wrapping_add(8960), 128);
				v70 = i9825e9e2c9dc719f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v58, a0, a1, a2, a4, v69, v33);
				v71 = ceq_r(v70, splat(0u32 as u32));
				v75 = orr_r(v71, cne_r(and_r(v70, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v76 = and_r(v58, v75);
				v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v78 = orr_r(v57, v76);
				v79 = bic_r(v58, v78);
				v80 = any(&v79);
				if v80 {
					'b19: {
						v102 = sub_r(and_r(v70, splat(268435455u32 as u32)), splat(1u32 as u32));
						v103 = a7;
						v104 = and_r(v79, v103);
						v105 = any(&v104);
						if v105 {
							v109 = lda_u64(add64(a2, splat64(8u64 as u64)), v104);
							v114 = lda_u32(add64(v109, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v104);
							v116 = bsl_r(v104, cge_r(v102, v114), a7);
							v119 = v116;
							break 'b19;
						} else {
							v119 = a7;
							break 'b19;
						}
					}
					'b22: {
						v120 = v119;
						v121 = and_r(v79, v120);
						v122 = any(&v121);
						if v122 {
							v125 = lda_u64(add64(a2, splat64(8u64 as u64)), v121);
							v131 = lda_u32(add64(v125, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
							v133 = bsl_r(v121, clt_r(v102, v131), v119);
							v136 = v133;
							break 'b22;
						} else {
							v136 = v119;
							break 'b22;
						}
					}
					'b25: {
						v137 = v136;
						v138 = and_r(v79, v137);
						v139 = any(&v138);
						if v139 {
							v141 = lda_u64(a2, v138);
							v143 = lda_u32(add64(a2, splat64(24u64 as u64)), v138);
							v148 = lda_u32(add64(v141, mul64(cat_w(add_r(v143, a4), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v138);
							v149 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, a0, v148);
							v151 = lda_u64(add64(v149, splat64(600u64 as u64)), v138);
							v157 = lda_u32(add64(v149, add64(v151, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 2])))), v138);
							v159 = bsl_r(v138, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v157.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v136);
							v162 = v159;
							break 'b25;
						} else {
							v162 = v136;
							break 'b25;
						}
					}
					v163 = bsl_r(v79, v162, v77);
					v63 = v163;
					break 'b7;
				} else {
					v63 = v77;
					break 'b7;
				}
			}
		} else {
			v63 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v63;
}

/// `consolidate_sort_items_inner`, called.
pub(super) unsafe fn i2882d28654d0e892(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = i6197517cdb1c9669(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

