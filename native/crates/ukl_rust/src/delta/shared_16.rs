//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_label_put`, called.
pub(super) unsafe fn i309b47aa37c9c40e(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			i8ec0376e3cec7632(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1df203ae2c2f6d8a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `merge_sort_inner`, called.
pub(super) unsafe fn i30c1ecd2745a30c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v130 = i75cdd49c186e72e6(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 2]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `fx_checked_here`, called.
pub(super) unsafe fn i30ccb6c249bf8b43(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v34: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v51: bool;
	'b10: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = 8u32.wrapping_mul(a1);
			v28 = (((v15.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = (v28 == 1u32);
					if v34 {
						v43 = (((v15.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == v21);
						v47 = v44;
						break 'b10;
					} else {
						v47 = v34;
						break 'b10;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v49 = (v28 == 3u32);
			v47 = v49;
			break 'b10;
		} else {
			v51 = (v28 == 0u32);
			v47 = v51;
			break 'b10;
		}
	}
	return v47;
}

/// `bloom_x`, called.
pub(super) unsafe fn i30fe8a18f258c3c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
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
	let mut v63: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(v23, v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v23, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, v23, v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v58, v63, v51, v56, v57);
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
			v18 = i909392f6eb458546(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `drop_parts_drop_items`'s chunk of every lane.
pub(super) unsafe fn i3108d09ad46069e7(cx: Cx) {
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
	iee809d185b44aca0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `killed_above`, called.
pub(super) unsafe fn i3122b9ac59e06bd3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v18 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
			v19 = ia48004150b2f0934(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v18, a3);
			v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
			v22 = and_r(v2, v21);
			v23 = bic_r(v2, v22);
			v24 = any(&v23);
			if v24 {
				(v32, v33, v34, v35) = (v23, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v22);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, a1);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								v52 = id8cf209c1756e92c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, add64(a0, mul64(cat_w(v33, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), v18, a2, a3);
								v53 = v52;
								v54 = and_r(v45, v53);
								v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v34);
								v56 = orr_r(v35, v54);
								v57 = bic_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v62 = bsl_r(v57, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v57, v62, v55, v56);
									continue 'l6;
								} else {
									(v38, v39) = (v56, v55);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v23, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v28 = v41;
					break 'b5;
				}
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i787d9acb26d6446d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `pl_fold`, called.
pub(super) unsafe fn i3129c915a11b0485(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v43: R<2>;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v113: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v168: R<4>;
	let mut v269: bool;
	let mut v184: bool;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v186: R<2>;
	let mut v264: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: R<2>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v328: R<2>;
	let mut v228: R<2>;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v329: bool;
	let mut v350: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v355: bool;
	let mut v416: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v357: R<2>;
	let mut v446: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v453: R<4>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v477: u32;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v393: R<4>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v492: R<4>;
	let mut v494: R<4>;
	let mut v497: R<4>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v538: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v549: R<4>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v403: R<2>;
	let mut v555: R<2>;
	v10 = k;
	v43 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v45 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), a4));
	v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v47), 1);
	v51 = add_r(v43, splat(416u32 as u32));
	v53 = add64(splat64(a3 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v51); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v55 = add_r(v50, splat(16u32 as u32));
	v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v55), 1);
	v59 = add_r(v50, splat(20u32 as u32));
	v62 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v59), 1);
	v63 = add_r(v50, splat(36u32 as u32));
	v66 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v63), 1);
	v67 = add_r(v50, splat(24u32 as u32));
	v70 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v67), 1);
	v71 = ceq_r(v62, splat(0u32 as u32));
	v72 = v71;
	v73 = bic_r(v10, v72);
	v76 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v66)), splat(12u32 as u32));
	v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
	v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
	v83 = and_r(v10, v82);
	v84 = bic_r(v10, v83);
	v85 = any(&v84);
	if v85 {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 64);
		v88 = fla((cx.fp as u64).wrapping_add(11520), 64);
		i1d914cdac87954f6(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v84, a0, a1, a2, a3, a4, v50);
		v90 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(28672), &v84, 64);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(11520), &v84, 64);
		v93 = add_r(v43, splat(424u32 as u32));
		v94 = add_r(v93, splat(0u32 as u32));
		v97 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v84, v94), 1);
		v99 = ne64(cat_w(v97, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v100 = add_r(v93, splat(4u32 as u32));
		v103 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v84, v100), 1);
		v104 = add_r(v50, splat(48u32 as u32));
		(v107, v108, v109, v110) = (v84, splat(0u32 as u32), splat64(0u64 as u64), v104);
		'l3: loop {
			'b8: {
				v111 = any(&v107);
				if v111 {
					v115 = clt_r(v108, v70);
					v116 = clt_r(v108, splat(64u32 as u32));
					v118 = and_r(v115, v116);
					v119 = and_r(v107, v118);
					v120 = any(&v119);
					if v120 {
						'b13: {
							v123 = v116;
							v124 = and_r(v119, v123);
							v125 = bic_r(v119, v123);
							v126 = mul_r(splat(4u32 as u32), v108);
							v127 = add_r(v93, v126);
							v130 = ld_u32(base_on(&v124, 0u64.wrapping_add((a3 as u64))), ix_on(v124, v127), 1);
							v132 = bsl_w(v125, splat64(0u64 as u64), cat_w(v130, R([vdupq_n_u32(0); 2])));
							v134 = add_r(add_r(v43, splat(680u32 as u32)), v126);
							v137 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v119, v134), 1);
							v138 = cat_w(v137, R([vdupq_n_u32(0); 2]));
							v140 = lt64(splat64(0u64 as u64), v132);
							v141 = and_r(v119, v140);
							v142 = any(&v141);
							if v142 {
								v145 = add64(v132, v138);
								v147 = v109;
								v148 = add64(v147, v145);
								v150 = lt64(v148, v147);
								v151 = bic_r(v141, v150);
								v153 = bsl_w(v141, bsl_w(v151, v148, splat64(18446744073709551615u64 as u64)), v109);
								v154 = add_r(v110, splat(16u32 as u32));
								v157 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v154), 1);
								v159 = sx64(v157);
								v160 = add_r(v110, splat(20u32 as u32));
								v163 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v160), 1);
								v165 = sx64(v163);
								(v181, v182, v183) = (v141, splat(0u32 as u32), splat(4294967295u32 as u32));
								'l12: loop {
									'b25: {
										v184 = any(&v181);
										if v184 {
											v193 = fla((cx.fp as u64).wrapping_add(9524), 64);
											v194 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 64);
											v195 = clt_r(v182, v194);
											v198 = and_r(v195, ceq_r(v183, splat(4294967295u32 as u32)));
											v199 = and_r(v181, v198);
											v200 = any(&v199);
											if v200 {
												'b35: {
													v203 = fla((cx.fp as u64).wrapping_add(9496), 64);
													v204 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 64);
													v205 = fla((cx.fp as u64).wrapping_add(9504), 64);
													v206 = ld_u64(((cx.fp as u64).wrapping_add(9504)) as *const u8, iota(0), 64);
													v207 = i555d8d70348c7656(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v199, a0, v204, v206, v182);
													v208 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v199, a0, v207);
													v209 = eq64(v208, v159);
													v210 = v209;
													v211 = and_r(v199, v210);
													v212 = any(&v211);
													if v212 {
														v215 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v211, a0, v207);
														v217 = bsl_r(v211, eq64(v215, v165), v209);
														v220 = v217;
														break 'b35;
													} else {
														v220 = v209;
														break 'b35;
													}
												}
												v221 = v220;
												v222 = and_r(v199, v221);
												v223 = bsl_r(v222, v182, v183);
												v224 = bic_r(v199, v83);
												v225 = any(&v224);
												if v225 {
													v228 = bsl_r(v224, add_r(v182, splat(1u32 as u32)), v182);
													(v181, v182, v183) = (v224, v228, v223);
													continue 'l12;
												} else {
													v186 = v223;
													break 'b25;
												}
											} else {
												v186 = v183;
												break 'b25;
											}
										} else {
											v186 = v183;
											break 'b25;
										}
									}
									v187 = bic_r(v141, v83);
									v189 = cne_r(v186, splat(4294967295u32 as u32));
									v190 = and_r(v187, v189);
									v191 = any(&v190);
									if v191 {
										v231 = add_r(v43, splat(936u32 as u32));
										v233 = add_r(v231, mul_r(splat(8u32 as u32), v186));
										v235 = add64(splat64(a3 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
										v236 = add_r(v108, splat(1u32 as u32));
										v238 = clt_r(v236, splat(64u32 as u32));
										v239 = and_r(v190, v238);
										v240 = bic_r(v190, v238);
										v242 = add_r(v93, mul_r(splat(4u32 as u32), v236));
										v245 = ld_u32(base_on(&v239, 0u64.wrapping_add((a3 as u64))), ix_on(v239, v242), 1);
										v248 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v190, bsl_w(v240, splat64(0u64 as u64), cat_w(v245, R([vdupq_n_u32(0); 2]))), 65536u64);
										{ let i = words2(v233); stj_u64(v190, bsl_w(v190, { let w0 = l64(v248); let w1 = l64(v132); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v251 = add_r(v43, splat(1448u32 as u32));
										v253 = add_r(v251, mul_r(splat(4u32 as u32), v186));
										v255 = add64(splat64(a3 as u64), cat_w(v253, R([vdupq_n_u32(0); 2])));
										v256 = add_r(v110, splat(28u32 as u32));
										v259 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v190, v256), 1);
										{ let i = words2(v253); stj_u32(v190, v259, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v168 = v153;
										break 'b13;
									} else {
										v168 = v153;
										break 'b13;
									}
								}
							} else {
								v168 = v109;
								break 'b13;
							}
						}
						v169 = add_r(v110, splat(8u32 as u32));
						v172 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v169), 1);
						v177 = bsl_r(v119, add_r(v110, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v172)))), v110);
						v178 = bic_r(v119, v83);
						v179 = any(&v178);
						if v179 {
							v264 = bsl_r(v178, add_r(v108, splat(1u32 as u32)), v108);
							(v107, v108, v109, v110) = (v178, v264, v168, v177);
							continue 'l3;
						} else {
							v113 = v168;
							break 'b8;
						}
					} else {
						v113 = v109;
						break 'b8;
					}
				} else {
					v113 = v109;
					break 'b8;
				}
			}
			(v267, v268) = (v84, splat(0u32 as u32));
			'l11: loop {
				'b22: {
					v269 = any(&v267);
					if v269 {
						v276 = clt_r(v268, add_r(v70, splat(1u32 as u32)));
						v279 = and_r(v276, clt_r(v268, splat(64u32 as u32)));
						v280 = and_r(v267, v279);
						v281 = any(&v280);
						if v281 {
							v284 = mul_r(splat(4u32 as u32), v268);
							v285 = add_r(v93, v284);
							{ let i = words2(v285); stj_u32(v280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v290 = add_r(add_r(v43, splat(680u32 as u32)), v284);
							{ let i = words2(v290); stj_u32(v280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v294 = bic_r(v280, v83);
							v295 = any(&v294);
							if v295 {
								v299 = bsl_r(v294, add_r(v268, splat(1u32 as u32)), v268);
								(v267, v268) = (v294, v299);
								continue 'l11;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b34: {
					v271 = v99;
					v272 = and_r(v84, v271);
					v273 = any(&v272);
					if v273 {
						v302 = add_r(v43, splat(420u32 as u32));
						{ let i = words2(v302); stj_u32(v272, v103, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v306 = add_r(v43, splat(408u32 as u32));
						{ let i = words2(v306); stj_u64(v272, v113, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b34;
					} else {
						break 'b34;
					}
				}
				'b42: {
					v312 = add_r(v43, splat(16u32 as u32));
					v315 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v84, v312), 1);
					v317 = ceq_r(v315, splat(0u32 as u32));
					v318 = and_r(v84, v317);
					v319 = bic_r(v84, v317);
					v320 = any(&v318);
					if v320 {
						'b43: {
							v323 = cne_r(v58, splat(4294967295u32 as u32));
							v324 = and_r(v318, v323);
							v325 = any(&v324);
							if v325 {
								v331 = fla((cx.fp as u64).wrapping_add(15360), 4);
								v332 = fla((cx.fp as u64).wrapping_add(15616), 4);
								v333 = ie59e98f4f55eba0b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v324, splat64(a0 as u64), v87, v58, v331, v332);
								v334 = cne_r(v333, splat(4294967295u32 as u32));
								v335 = v334;
								v336 = and_r(v324, v335);
								v337 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v339 = and_r(v334, cne_r(v337, splat(4294967295u32 as u32)));
								v340 = v339;
								v341 = and_r(v324, v340);
								v342 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v343 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v346 = bsl_r(v324, and_r(v339, cne_r(v342, v343)), splat(if false { u32::MAX } else { 0 }));
								v349 = v346;
								break 'b43;
							} else {
								v349 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						v350 = fla((cx.fp as u64).wrapping_add(15360), 4);
						{ let i = words2(iota(0)); stj_u32(v318, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v353, v354) = (v318, v349);
						'l46: loop {
							'b57: {
								v355 = any(&v353);
								if v355 {
									v363 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
									v364 = fla((cx.fp as u64).wrapping_add(9524), 64);
									v365 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 64);
									v366 = clt_r(v363, v365);
									v369 = and_r(v366, ceq_r(v354, R([vdupq_n_u32(0); 2])));
									v370 = and_r(v353, v369);
									v371 = any(&v370);
									if v371 {
										'b65: {
											v374 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v375 = cne_r(v374, v58);
											v376 = v375;
											v377 = and_r(v370, v376);
											v378 = any(&v377);
											if v378 {
												v381 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v382 = i34ac2c1bb3d0fc26(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v377, splat64(a0 as u64), v87, v381);
												v383 = bsl_r(v377, v382, v375);
												v386 = v383;
												break 'b65;
											} else {
												v386 = v375;
												break 'b65;
											}
										}
										'b77: {
											v387 = v386;
											v388 = and_r(v370, v387);
											v389 = any(&v388);
											if v389 {
												v391 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v392 = (((cx.fp as u64).wrapping_add(15360).wrapping_add(first(&v388) as u64 * 4)) as *const u32).read_unaligned();
												v393 = i0a415018f8cc762c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v388, splat64(a0 as u64), v87, v392);
												v395 = bsl_r(v388, lt64(splat64(0u64 as u64), v393), v386);
												v398 = v395;
												break 'b77;
											} else {
												v398 = v386;
												break 'b77;
											}
										}
										v399 = bsl_r(v370, v398, v354);
										v400 = bic_r(v370, v83);
										v401 = any(&v400);
										if v401 {
											v403 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											{ let i = words2(iota(0)); stj_u32(v400, add_r(v403, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v353, v354) = (v400, v399);
											continue 'l46;
										} else {
											v357 = v399;
											break 'b57;
										}
									} else {
										v357 = v354;
										break 'b57;
									}
								} else {
									v357 = v354;
									break 'b57;
								}
							}
							v358 = bic_r(v318, v83);
							v359 = v357;
							v360 = and_r(v358, v359);
							v361 = bsl_r(v360, splat(1u32 as u32), splat(0u32 as u32));
							v328 = v361;
							break 'b42;
						}
					} else {
						v328 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b49: {
					v329 = any(&v319);
					if v329 {
						v409 = cne_r(v315, splat(4u32 as u32));
						v410 = and_r(v319, v409);
						v411 = any(&v410);
						if v411 {
							v416 = add_r(v43, splat(408u32 as u32));
							v419 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v410, v416), 1);
							v420 = add_r(v43, splat(0u32 as u32));
							v423 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v410, v420), 1);
							v424 = v423;
							v425 = add_r(v43, splat(420u32 as u32));
							v428 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v410, v425), 1);
							v429 = cat_w(v428, R([vdupq_n_u32(0); 2]));
							v430 = v424;
							v432 = lt64(splat64(1u64 as u64), v429);
							v433 = bic_r(v410, v432);
							v435 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v410, v430, bsl_w(v433, splat64(1u64 as u64), v429));
							v437 = lt64(splat64(1u64 as u64), v419);
							v438 = bic_r(v410, v437);
							v439 = bsl_w(v438, splat64(1u64 as u64), v419);
							(v442, v443, v444, v445) = (v410, splat(0u32 as u32), v439, splat(if false { u32::MAX } else { 0 }));
							'l52: loop {
								'b64: {
									v446 = any(&v442);
									if v446 {
										v453 = fla((cx.fp as u64).wrapping_add(9524), 64);
										v454 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 64);
										v456 = clt_r(v443, v454);
										v457 = and_r(v442, v456);
										v458 = any(&v457);
										if v458 {
											'b74: {
												v461 = i34ac2c1bb3d0fc26(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v457, splat64(a0 as u64), v87, v443);
												v463 = ceq_r(v461, R([vdupq_n_u32(0); 2]));
												v464 = and_r(v457, v463);
												v465 = bic_r(v457, v464);
												v466 = bic_r(v465, v83);
												v467 = any(&v466);
												if v467 {
													'b78: {
														v470 = add_r(v43, splat(152u32 as u32));
														v472 = add_r(v470, mul_r(splat(4u32 as u32), v443));
														v475 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v466, v472), 1);
														v476 = cat_w(v475, R([vdupq_n_u32(0); 2]));
														v477 = (words2(v443)[first(&v466) & 7] as u32);
														v478 = i0a415018f8cc762c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v466, splat64(a0 as u64), v87, v477);
														v479 = lt64(splat64(0u64 as u64), v476);
														v482 = and_r(v479, lt64(v476, v478));
														v483 = and_r(v466, v482);
														v484 = any(&v483);
														if v484 {
															v492 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v483, v444, v478);
															v494 = bsl_w(v483, bsl_w(v483, { let w0 = l64(v492); let w1 = l64(v476); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v444);
															v497 = v494;
															break 'b78;
														} else {
															v497 = v444;
															break 'b78;
														}
													}
													v498 = eq64(v419, splat64(0u64 as u64));
													v499 = v498;
													v500 = and_r(v466, v499);
													v502 = add_r(add_r(v43, splat(88u32 as u32)), v443);
													v505 = ld_u8(base_on(&v500, 0u64.wrapping_add((a3 as u64))), ix_on(v500, v502), 1);
													v508 = and_r(v498, cne_r(v505, splat(0u32 as u32)));
													v509 = v508;
													v510 = and_r(v466, v509);
													v512 = lt64(splat64(1u64 as u64), v476);
													v513 = bic_r(v510, v512);
													v518 = and_r(v508, ge64(v478, mul64(splat64(2u64 as u64), bsl_w(v513, splat64(1u64 as u64), v476))));
													v519 = and_r(v466, v518);
													v520 = bsl_r(v519, splat(if true { u32::MAX } else { 0 }), v445);
													(v487, v488) = (v497, v520);
													break 'b74;
												} else {
													(v487, v488) = (v444, v445);
													break 'b74;
												}
											}
											v489 = bic_r(v457, v83);
											v490 = any(&v489);
											if v490 {
												v523 = bsl_r(v489, add_r(v443, splat(1u32 as u32)), v443);
												(v442, v443, v444, v445) = (v489, v523, v487, v488);
												continue 'l52;
											} else {
												(v448, v449) = (v487, v488);
												break 'b64;
											}
										} else {
											(v448, v449) = (v444, v445);
											break 'b64;
										}
									} else {
										(v448, v449) = (v444, v445);
										break 'b64;
									}
								}
								v450 = bic_r(v410, v83);
								v451 = any(&v450);
								if v451 {
									'b83: {
										v526 = and_r(v450, v271);
										v527 = any(&v526);
										if v527 {
											'b86: {
												v530 = lt64(v435, splat64(250u64 as u64));
												v532 = and_r(v530, ge64(v419, splat64(250u64 as u64)));
												v533 = v532;
												v534 = bic_r(v526, v533);
												v535 = any(&v534);
												if v535 {
													v549 = i2dd8b019febc47f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v534, 8u64, v435);
													v551 = bsl_r(v534, lt64(v549, v419), v532);
													v554 = v551;
													break 'b86;
												} else {
													v554 = v532;
													break 'b86;
												}
											}
											v555 = bsl_r(v526, v554, v99);
											v538 = v555;
											break 'b83;
										} else {
											v538 = v99;
											break 'b83;
										}
									}
									v539 = v538;
									v540 = and_r(v450, v539);
									v541 = bic_r(v450, v539);
									v542 = bsl_r(v540, splat(2u32 as u32), v328);
									v545 = orr_r(ge64(v448, splat64(250u64 as u64)), v449);
									v546 = and_r(v541, v545);
									v547 = bsl_r(v546, splat(1u32 as u32), v542);
									v414 = v547;
									break 'b49;
								} else {
									v414 = v328;
									break 'b49;
								}
							}
						} else {
							v414 = v328;
							break 'b49;
						}
					} else {
						v414 = v328;
						break 'b49;
					}
				}
				if v85 {
					{ let i = words2(v51); stj_u32(v84, v414, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `pl_kf`, called.
pub(super) unsafe fn i31b7000185c274f1(cx: Cx, k: R<2>, a0: u64, a1: u64) {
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
		v30 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8368);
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
		v40 = (cx.fp as u64).wrapping_add(8372);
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
		v48 = (cx.fp as u64).wrapping_add(8376);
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
		v56 = (cx.fp as u64).wrapping_add(8380);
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
		v64 = (cx.fp as u64).wrapping_add(8384);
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
		v72 = (cx.fp as u64).wrapping_add(8388);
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
		v80 = (cx.fp as u64).wrapping_add(8392);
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
		v88 = (cx.fp as u64).wrapping_add(8396);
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
		v96 = (cx.fp as u64).wrapping_add(8400);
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
	v104 = (cx.fp as u64).wrapping_add(15360);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `kill_place_pass`, called.
pub(super) unsafe fn i31e8a26b8375d45f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	v0 = k;
	v11 = (l64(a0)[first(&v0) & 7] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0) & 7] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0) & 7] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i74b4e27cff55dc15(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 2])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i3e95205ee71f6670(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `wv_end`, called.
pub(super) unsafe fn i321f87edc96bbf3a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(488u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = i434e77a1a391f423(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `probe_of2`, called.
pub(super) unsafe fn i321f90f0b5fc4a94(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	v1 = k;
	v9 = (cx.fp as u64).wrapping_add(6912);
	v10 = (cx.fp as u64).wrapping_add(18688);
	i1490985849d93c70(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(60416);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 368);
	v15 = (cx.fp as u64).wrapping_add(7216);
	(((v15 as u64)) as *mut u32).write_unaligned(2u32);
	v17 = (cx.fp as u64).wrapping_add(7192);
	v18 = (a2 as u64);
	(((v17 as u64)) as *mut u64).write_unaligned(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v23 = (cx.fp as u64).wrapping_add(7176);
	(((v23 as u64)) as *mut i64).write_unaligned(a3);
	v25 = (cx.fp as u64).wrapping_add(7184);
	(((v25 as u64)) as *mut i64).write_unaligned(a5);
	v27 = (cx.fp as u64).wrapping_add(30720);
	core::ptr::copy((v9 as u64) as *const u8, (v27 as u64) as *mut u8, 368);
	return ;
}

/// `wv_map_holds`, called.
pub(super) unsafe fn i3226355038e9fda1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v21: bool;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v91: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v138: bool;
	let mut v120: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v166: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a5)[first(&v2) & 7] as u64);
		v40 = eq64(a5, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b7: {
				v46 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
				v49 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v50 = and_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a2, splat64(8u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = mul_r(splat(8u32 as u32), v46);
					v65 = lda_u32(add64(v58, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v72 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v65), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v73 = lda_u64(v57, v50);
					v79 = lda_u32(add64(v73, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					(v87, v88, v89, v90) = (v50, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v10);
					'l6: loop {
						'b14: {
							v91 = any(&v87);
							if v91 {
								v100 = clt_r(v88, a6);
								v101 = and_r(v87, v100);
								v102 = any(&v101);
								if v102 {
									v105 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v101, a0, a1, v65, v72, v79, v88);
									v109 = lda_u64(add64(a5, mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v101);
									v111 = ne64(v105, v109);
									v112 = and_r(v101, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v89);
									v114 = orr_r(v90, v112);
									v115 = bic_r(v101, v114);
									v116 = any(&v115);
									if v116 {
										v120 = bsl_r(v115, add_r(v88, splat(1u32 as u32)), v88);
										(v87, v88, v89, v90) = (v115, v120, v113, v114);
										continue 'l6;
									} else {
										(v93, v94) = (v114, v113);
										break 'b14;
									}
								} else {
									(v93, v94) = (v90, v89);
									break 'b14;
								}
							} else {
								(v93, v94) = (v90, v89);
								break 'b14;
							}
						}
						v95 = bic_r(v50, v93);
						v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v94);
						v97 = orr_r(v93, v95);
						(v82, v83) = (v97, v96);
						break 'b7;
					}
				} else {
					(v82, v83) = (v10, splat(if v21 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v84 = bic_r(v2, v82);
			v85 = any(&v84);
			if v85 {
				v123 = lda_u64(a2, v84);
				v125 = lda_u32(add64(a2, splat64(24u64 as u64)), v84);
				v130 = lda_u32(add64(v123, mul64(cat_w(add_r(v125, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
				v131 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v84, a0, v130);
				(v134, v135, v136, v137) = (v84, splat(0u32 as u32), v83, v82);
				'l15: loop {
					'b22: {
						v138 = any(&v134);
						if v138 {
							v146 = clt_r(v135, a6);
							v147 = and_r(v134, v146);
							v148 = any(&v147);
							if v148 {
								v151 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v147, v131, v46, v135);
								v155 = lda_u64(add64(a5, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v147);
								v157 = ne64(v151, v155);
								v158 = and_r(v147, v157);
								v159 = bsl_r(v158, splat(if false { u32::MAX } else { 0 }), v136);
								v160 = orr_r(v137, v158);
								v161 = bic_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									v166 = bsl_r(v161, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135, v136, v137) = (v161, v166, v159, v160);
									continue 'l15;
								} else {
									(v140, v141) = (v160, v159);
									break 'b22;
								}
							} else {
								(v140, v141) = (v137, v136);
								break 'b22;
							}
						} else {
							(v140, v141) = (v137, v136);
							break 'b22;
						}
					}
					v142 = bic_r(v84, v140);
					v143 = bsl_r(v142, splat(if true { u32::MAX } else { 0 }), v141);
					v55 = v143;
					break 'b5;
				}
			} else {
				v55 = v83;
				break 'b5;
			}
		} else {
			v53 = i2dfb123d80702a86(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, v28, v33, a3, a4, v38, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `consolidate_digests_items_n`, called.
pub(super) unsafe fn i323b7c5e7f0f10f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v3 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(26112), 64);
		cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v3);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v41 = ld_u64(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 64);
			v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v37);
			v47 = bsl_r(v37, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v43, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v50 = v47;
			break 'b3;
		} else {
			v50 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v50;
}

/// `sk_varint`, called.
pub(super) unsafe fn i324a57a590b40a4b(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v19: u64;
	let mut v21: R<4>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v60: R<2>;
	let mut v65: R<4>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v36 = clt_r(v24, splat(64u32 as u32));
						v37 = and_r(v23, v36);
						v38 = any(&v37);
						if v38 {
							v41 = ib82afb036c59f16c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v37, a0);
							v42 = v41;
							v44 = cat_w(and_r(v42, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
							v48 = bsl_w(v37, orr_r(v25, shlv64(v44, and_r(lo::<2, 4>(cat_w(v24, R([vdupq_n_u32(0); 2]))), splat(63)))), v25);
							v51 = ceq_r(and_r(v42, splat(128u32 as u32)), splat(0u32 as u32));
							v52 = and_r(v37, v51);
							v53 = bsl_w(v52, v48, v26);
							v54 = orr_r(v27, v52);
							v55 = bic_r(v37, v54);
							v56 = any(&v55);
							if v56 {
								v60 = bsl_r(v55, add_r(v24, splat(7u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v55, v60, v48, v53, v54);
								continue 'l3;
							} else {
								(v30, v31) = (v54, v53);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v2, v30);
				v33 = any(&v32);
				if v33 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v32, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v65 = bsl_w(v32, splat64(0u64 as u64), v31);
					v21 = v65;
					break 'b4;
				} else {
					v21 = v31;
					break 'b4;
				}
			}
		} else {
			v19 = i6fa733a21cacadef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `chains_scan`'s chunk of every lane.
pub(super) unsafe fn i3286f1665a7d10a9(cx: Cx) {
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
	icc123eedf22b3ed7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_join_write_inner`, called.
pub(super) unsafe fn i32d7140a036c7afc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v55: u32;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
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
	let mut v291: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v294: u32;
	let mut v295: u64;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v306: u32;
	let mut v307: u64;
	let mut v308: u64;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v318: R<2>;
	v13 = k;
	v55 = 0u32;
	v58 = 0u64;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(43520);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v13, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v13, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v13, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v13, v110);
		v112 = bic_r(v13, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v112, v65, v128);
			v131 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v135 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v131 as u32), v93), splat(3u32 as u32))));
			v138 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v135), 1);
			v139 = (((v82 as u64)) as *const u32).read_unaligned();
			v142 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v143 = and_r(v112, v142);
			v144 = orr_r(v111, v143);
			v145 = bic_r(v112, v144);
			v146 = any(&v145);
			if v146 {
				v149 = v79.wrapping_add(20u64);
				v150 = (((v149 as u64)) as *const u32).read_unaligned();
				v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v145, v65, v150);
				v152 = if66e40041b6a9ec0(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v145, v126, v151, v129, v93, v139, 2u32);
				v154 = ceq_r(v152, splat(4294967295u32 as u32));
				v155 = and_r(v145, v154);
				v156 = orr_r(v144, v155);
				v157 = bic_r(v145, v156);
				v158 = any(&v157);
				if v158 {
					'b17: {
						v161 = (cx.fp as u64).wrapping_add(21248);
						v162 = v79.wrapping_add(24u64);
						v163 = (((v162 as u64)) as *const u32).read_unaligned();
						v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v163);
						v166 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v166);
						v169 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v171 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v172 = (cx.fp as u64).wrapping_add(22784);
						i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v79, v164, v167, 8u32, v169, v171);
						v174 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 48);
						core::ptr::copy((v172 as u64) as *const u8, (v161 as u64) as *mut u8, 48);
						v177 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v126, v129, v93, v139);
						v178 = v177;
						v179 = and_r(v157, v178);
						v180 = bic_r(v157, v178);
						v181 = any(&v179);
						if v181 {
							v185 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v186 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v179, v65, v185);
							v189 = v186;
							break 'b17;
						} else {
							v189 = v58;
							break 'b17;
						}
					}
					'b20: {
						v190 = any(&v180);
						if v190 {
							v193 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v194 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v180, v65, v193);
							v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
							v198 = v195;
							break 'b20;
						} else {
							v198 = splat64(v189 as u64);
							break 'b20;
						}
					}
					v199 = and_r(v138, splat(268435455u32 as u32));
					v200 = v79.wrapping_add(8u64);
					v201 = (((v200 as u64)) as *const u32).read_unaligned();
					v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v201);
					v203 = v79.wrapping_add(12u64);
					v204 = (((v203 as u64)) as *const u32).read_unaligned();
					v205 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v204);
					v206 = (((v149 as u64)) as *const u32).read_unaligned();
					v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v206);
					v208 = (((v162 as u64)) as *const u32).read_unaligned();
					v209 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v208);
					v210 = i4487d61982dcc91c(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v126, v202, v205, v207, v209, v161, v129, v93, v152, 2u32);
					v211 = (((v200 as u64)) as *const u32).read_unaligned();
					v212 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v211);
					v213 = (((v203 as u64)) as *const u32).read_unaligned();
					v214 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v213);
					v215 = (((v149 as u64)) as *const u32).read_unaligned();
					v216 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v215);
					v217 = (((v162 as u64)) as *const u32).read_unaligned();
					v218 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, v65, v217);
					v219 = i70ce14543335cf9c(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v157, splat64(v65 as u64), splat64(v126 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v161 as u64), splat64(v129 as u64), v93, v152, 2u32, v198, v199);
					v220 = add_r(v199, v219);
					(v222, v223) = (v157, v220);
					'l21: loop {
						'b26: {
							v224 = any(&v222);
							if v224 {
								v235 = clt_r(v223, add_r(v199, v210));
								v236 = and_r(v222, v235);
								v237 = any(&v236);
								if v237 {
									i8a1aec6d735f3f1f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v236, v198, v223);
									v241 = bic_r(v236, v156);
									v242 = any(&v241);
									if v242 {
										v246 = bsl_r(v241, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223) = (v241, v246);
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
							v226 = ceq_r(v177, R([vdupq_n_u32(0); 2]));
							v228 = and_r(v226, cne_r(v219, splat(0u32 as u32)));
							v229 = v228;
							v230 = and_r(v157, v229);
							v231 = any(&v230);
							if v231 {
								v249 = (((v162 as u64)) as *const u32).read_unaligned();
								v250 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v230, v65, v249);
								v251 = v250.wrapping_add(328u64);
								v252 = { let a = [(v251 as u64); 8]; let xs = words2(v219); let ys = [0; 8]; let b = bits(&v230); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v255 = clt_r(add_r(v252, v219), v252);
								v256 = and_r(v230, v255);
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
							if v231 {
								v265 = ib38af845e98b3672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v230, v126, v152);
								v266 = bsl_r(v230, v265, v228);
								v269 = v266;
								break 'b36;
							} else {
								v269 = v228;
								break 'b36;
							}
						}
						'b41: {
							v270 = v269;
							v271 = and_r(v157, v270);
							v272 = any(&v271);
							if v272 {
								v274 = (((v162 as u64)) as *const u32).read_unaligned();
								v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v271, v65, v274);
								v276 = v275.wrapping_add(376u64);
								v277 = { let a = [(v276 as u64); 8]; let xs = words2(v219); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v280 = clt_r(add_r(v277, v219), v277);
								v281 = and_r(v271, v280);
								v282 = any(&v281);
								if v282 {
									{ let b = bits(&v281); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v276.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v285 = v226;
							v286 = and_r(v157, v285);
							v287 = bic_r(v157, v285);
							v288 = any(&v286);
							if v288 {
								v294 = (((v149 as u64)) as *const u32).read_unaligned();
								v295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v286, v65, v294);
								v296 = i6063f6d81ce087b9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v286, v65, v126, v295, v161, v129, v93, v152);
								v299 = v296;
								break 'b44;
							} else {
								v299 = splat(v55 as u32);
								break 'b44;
							}
						}
						v300 = bsl_r(v287, splat(0u32 as u32), v299);
						v302 = cne_r(v300, splat(0u32 as u32));
						v303 = and_r(v157, v302);
						v304 = any(&v303);
						if v304 {
							v306 = (((v162 as u64)) as *const u32).read_unaligned();
							v307 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v303, v65, v306);
							v308 = v307.wrapping_add(336u64);
							v309 = { let a = [(v308 as u64); 8]; let xs = words2(v300); let ys = [0; 8]; let b = bits(&v303); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v312 = clt_r(add_r(v309, v300), v309);
							v313 = and_r(v303, v312);
							v314 = any(&v313);
							if v314 {
								{ let b = bits(&v313); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v308.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe fn i33264f12ffc228cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v216: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v219: R<4>;
	let mut v221: R<4>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(107008);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v114 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v68, v71, true);
				v116 = fla((cx.fp as u64).wrapping_add(110080), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(110080), &v101, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v101, 216);
				v119 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v121);
				v123 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(35840), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v122, v124);
				v127 = fla((cx.fp as u64).wrapping_add(93184), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(93184), &v101, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v101, 64);
				v130 = (((v120 as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v130);
				v132 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v134 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v134);
				v136 = fla((cx.fp as u64).wrapping_add(90112), 64);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v138 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v101);
				v141 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v135 as u64), v113, v140);
				v143 = fla((cx.fp as u64).wrapping_add(116224), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(116224), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(0u64 as u64)), v101);
				v151 = clt_r(v82, v149);
				v152 = and_r(v101, v151);
				v153 = any(&v152);
				if v153 {
					ia0815d452a9d9aae(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v152, v113, v119, v82);
					i04dfb64ee3523ef2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v152, v113, v119, v82);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v160 = fla((cx.fp as u64).wrapping_add(44800), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
				v162 = fla((cx.fp as u64).wrapping_add(105984), 216);
				cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(105984), &v101, 216);
				v164 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
				v165 = fla((cx.fp as u64).wrapping_add(51712), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
				cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(105984), &v101, 216);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v170 = add_r(v164, v169);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(4u64 as u64)), v101);
				v177 = clt_r(v82, mul_r(v170, v174));
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(58624), 480);
					ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, splat64(v131 as u64));
					v183 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(127488), &v178, 480);
					i23dc8c54452362de(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, splat64(v131 as u64), v132, v181, v82);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(20152), 216);
			v189 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 216);
			v190 = iaeb14eca4664f5aa(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v189);
			cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
			v192 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
			v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v101);
			v197 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v194, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v199, v200) = (v101, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v201 = any(&v199);
					if v201 {
						v210 = clt_r(v200, v197);
						v211 = and_r(v199, v210);
						v212 = any(&v211);
						if v212 {
							v216 = bsl_r(v211, mul_r(v200, splat(2u32 as u32)), v200);
							(v199, v200) = (v211, v216);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v205 = clt_r(v82, mul_r(v190, v200));
				v206 = and_r(v101, v205);
				v207 = any(&v206);
				if v207 {
					v219 = fla((cx.fp as u64).wrapping_add(73984), 480);
					ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v206, v113, splat64(v131 as u64));
					v221 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(73984), (cx.fp as u64).wrapping_add(127488), &v206, 480);
					i43eef8486c76a98b(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v206, v113, splat64(v131 as u64), v219, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `seq_line`, called.
pub(super) unsafe fn i3356a902cba1bfbd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words2(iota(0)); stj_u32(v2, splat(v64 as u32), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i33cc1f44aec6c19e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v22: R<4>;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v138: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v167: R<2>;
	let mut v152: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v210: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<2, 4>(shrv64(v35, and_r(lo::<2, 4>(cat_w(v39, R([vdupq_n_u32(0); 2]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<2, 4>(v35)), v52);
		v57 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(a1, and_r((lo::<2, 4>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, a1), 1);
				v83 = i2766760ec2d9aa66(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, a1, a2, a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				v88 = cne_r(and_r(ceq_r(v82, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v89 = and_r(v67, v88);
				v90 = bic_r(v67, v88);
				v91 = any(&v89);
				if v91 {
					'b14: {
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v84), 1);
						v99 = bsl_r(v89, v98, splat(0u32 as u32));
						v101 = bsl_w(v89, cat_w(v99, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v102 = add_r(a1, splat(4u32 as u32));
						v105 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v102), 1);
						v106 = bsl_r(v89, v105, splat(0u32 as u32));
						v110 = cne_r(and_r(ceq_r(v106, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v111 = and_r(v89, v110);
						v112 = bic_r(v89, v110);
						v113 = bsl_w(v111, v101, splat64(0u64 as u64));
						v114 = any(&v112);
						if v114 {
							'b17: {
								v128 = cne_r(and_r(ceq_r(v106, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v129 = and_r(v112, v128);
								v130 = bic_r(v112, v128);
								v133 = bsl_w(v129, sx64(v99), splat64(0u64 as u64));
								v134 = any(&v130);
								if v134 {
									'b19: {
										v144 = bsl_r(v130, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v147 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v144), 1);
										v148 = bsl_r(v130, v147, splat(0u32 as u32));
										if v134 {
											(v154, v155, v156, v157, v158) = (v130, splat(0u32 as u32), v148, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v162 = cne_r(and_r(clt_r(v155, v156), splat(1)), splat((0i64 as i32) as u32));
													v163 = and_r(v154, v162);
													v164 = bic_r(v154, v162);
													v165 = any(&v163);
													if v165 {
														v173 = add_r(v155, R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v155).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v176 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v179 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v163, v176), 1);
														v181 = and_r(cle_r(v179, a3), splat(1));
														v182 = add_r(v173, splat(1u32 as u32));
														v184 = cne_r(v181, splat((0i64 as i32) as u32));
														v185 = bic_r(v163, v184);
														v186 = bsl_r(v185, v155, v182);
														v187 = bsl_r(v185, v173, v156);
														v188 = bsl_r(v163, v186, v155);
														v189 = bsl_r(v163, v187, v156);
														(v192, v193) = (v188, v189);
														break 'b24;
													} else {
														(v192, v193) = (v155, v156);
														break 'b24;
													}
												}
												v194 = bsl_r(v164, v192, v157);
												v195 = orr_r(v158, v164);
												v196 = bic_r(v154, v195);
												v197 = any(&v196);
												if v197 {
													(v154, v155, v156, v157, v158) = (v196, v192, v193, v194, v195);
													continue 'l18;
												} else {
													v167 = v194;
													break 'b19;
												}
											}
										} else {
											v167 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v134 {
										v203 = add_r(add_r(v144, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v206 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v130, v203), 1);
										v210 = bsl_w(v130, orr_r(shl64(cat_w(v206, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v101), v133);
										v151 = v210;
										break 'b17;
									} else {
										v151 = v133;
										break 'b17;
									}
								} else {
									v151 = v133;
									break 'b17;
								}
							}
							v152 = bsl_w(v112, v151, v113);
							v137 = v152;
							break 'b14;
						} else {
							v137 = v113;
							break 'b14;
						}
					}
					v138 = bsl_w(v89, v137, splat64(0u64 as u64));
					v117 = v138;
					break 'b11;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v120 = ld_u64(base_on(&v90, 0u64.wrapping_add((a0 as u64))), ix_on(v90, v84), 1);
			v122 = bsl_w(v67, bsl_w(v90, v120, v117), v77);
			v94 = v122;
			break 'b8;
		} else {
			v94 = v77;
			break 'b8;
		}
	}
	return v94;
}

/// `wv_rfits`, called.
pub(super) unsafe fn i33f43ad788bf7a0d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v17: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v30: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v22, v23, v24, v25) = (v2, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v33 = add_r(a1, splat(8u32 as u32));
				v36 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v22, v33), 1);
				v38 = clt_r(v23, v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23))));
						v48 = add64(splat64(v20 as u64), cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v39, v46), 1);
						v51 = ceq_r(v49, splat(3u32 as u32));
						v52 = and_r(v39, v51);
						v53 = bic_r(v39, v51);
						v54 = any(&v52);
						if v54 {
							v57 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, a2, a3, v23);
							v58 = add_r(v46, splat(4u32 as u32));
							v61 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v52, v58), 1);
							v64 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v61.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v66 = ne64(v57, v64);
							v67 = and_r(v52, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v24);
							v69 = orr_r(v25, v67);
							(v72, v73) = (v68, v69);
							break 'b9;
						} else {
							(v72, v73) = (v24, v25);
							break 'b9;
						}
					}
					'b14: {
						v74 = any(&v53);
						if v74 {
							'b15: {
								v76 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v53, v46), 1);
								v77 = ceq_r(v76, splat(2u32 as u32));
								v79 = orr_r(v77, ceq_r(v76, splat(4u32 as u32)));
								v81 = orr_r(v79, ceq_r(v76, splat(5u32 as u32)));
								v82 = v81;
								v83 = and_r(v53, v82);
								v84 = any(&v83);
								if v84 {
									v92 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, a2, a3, v23);
									v93 = i1376e2de3d476374(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, a0, v46);
									v95 = bsl_r(v83, ne64(v92, v93), v81);
									v98 = v95;
									break 'b15;
								} else {
									v98 = v81;
									break 'b15;
								}
							}
							v99 = v98;
							v100 = and_r(v53, v99);
							v101 = bsl_r(v100, splat(if false { u32::MAX } else { 0 }), v72);
							v102 = orr_r(v73, v100);
							(v87, v88) = (v102, v101);
							break 'b14;
						} else {
							(v87, v88) = (v73, v72);
							break 'b14;
						}
					}
					v89 = bic_r(v39, v87);
					v90 = any(&v89);
					if v90 {
						v105 = bsl_r(v89, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v89, v105, v88, v87);
						continue 'l1;
					} else {
						(v28, v29) = (v87, v88);
						break 'b6;
					}
				} else {
					(v28, v29) = (v25, v24);
					break 'b6;
				}
			} else {
				(v28, v29) = (v25, v24);
				break 'b6;
			}
		}
		v30 = bic_r(v2, v28);
		return bsl_r(v30, splat(if true { u32::MAX } else { 0 }), v29);
	}
}

/// `k0_index_one`, called.
pub(super) unsafe fn i342a5417ee1e519e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (cx.fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (cx.fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (cx.fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let a = at(0u64.wrapping_add((v45 as u64)), v46, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v59 = bsl_r(v54, and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32)), v42);
			if v55 {
				(v41, v42, v43) = (v54, v59, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

