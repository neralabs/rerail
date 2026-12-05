//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_of2`, called.
pub(super) unsafe fn i86cec2aef3dffb70(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v22: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	'b3: {
		v1 = k;
		v9 = fla((cx.fp as u64).wrapping_add(6912), 368);
		v10 = fla((cx.fp as u64).wrapping_add(18688), 368);
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, splat(a1 as u32));
			v18 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60416), &v1, 368);
			break 'b3;
		} else {
			i1490985849d93c70(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, v11, a1);
			v22 = (cx.fp as u64).wrapping_add(60416);
			cpy(at((cx.fp as u64).wrapping_add(18688), iota(0), 368), [(v22 as u64); 8], &v1, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v1, 368);
	v26 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(7192), 368);
	v29 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v29 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(7176), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(7184), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `chains_place`'s chunk of every lane.
pub(super) unsafe fn i86ed64eb97e3385b(cx: Cx) {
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
	i07529498761f8980(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `anti_rows_header_inner`, called.
pub(super) unsafe fn i86ede6da43bd5f94(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v111: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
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
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = (((v68.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v111.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v117 = v65.wrapping_add(8u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v118);
				v121 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, ((v121 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v119, v123);
				v125 = (((v117 as u64)) as *const u32).read_unaligned();
				v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v51, v125);
				v127 = (((v51 as u64)) as *const u64).read_unaligned();
				v128 = (((v117 as u64)) as *const u32).read_unaligned();
				v129 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v127, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id7434d327b2510db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v98, v126, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `live_row`, called.
pub(super) unsafe fn i8731458198c3cbfe(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v14: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla((cx.fp as u64).wrapping_add(7680), 80);
						v24 = fla((cx.fp as u64).wrapping_add(10240), 80);
						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, a0, v9);
						v26 = fla((cx.fp as u64).wrapping_add(22528), 80);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v19, 80);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v19, 80);
						v29 = ibbf5d16f091a7634(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla((cx.fp as u64).wrapping_add(7732), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7732)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `ic_data`, called.
pub(super) unsafe fn i87466513517b937f(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i875e2002df70dd36(cx: Cx) {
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
	i783b57fe3c7b038c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_key_col`, called.
pub(super) unsafe fn i8760d7083dbadf09(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v17, v13);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v13, v17);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i876484710c5a5a4c(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `phase_encplan`, called.
pub(super) unsafe fn i876dcf6ced44b4f9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u32;
	let mut v116: u32;
	let mut v119: i64;
	let mut v122: i32;
	let mut v126: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: i64;
	let mut v134: i32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v141: i64;
	let mut v144: i32;
	let mut v148: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v153: bool;
	let mut v245: bool;
	let mut v100: u32;
	let mut v108: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v247: R<2>;
	let mut v163: R<2>;
	let mut v166: R<4>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v258: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v179: bool;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v283: u32;
	let mut v284: u32;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v296: u32;
	let mut v298: u64;
	let mut v301: R<2>;
	let mut v302: u32;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v181: R<2>;
	let mut v308: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v356: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v365: u32;
	let mut v366: u32;
	let mut v372: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: u64;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v324: R<2>;
	let mut v744: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v309: u32;
	let mut v383: u64;
	let mut v384: i64;
	let mut v385: i64;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v314: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: u64;
	let mut v394: i64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v736: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: u64;
	let mut v757: u64;
	let mut v758: u32;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v763: u64;
	let mut v764: u32;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: u64;
	let mut v774: u64;
	let mut v776: u64;
	let mut v778: u64;
	let mut v780: u32;
	let mut v781: u32;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v405: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: u64;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u32;
	let mut v427: R<2>;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v444: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v791: R<2>;
	let mut v793: u32;
	let mut v797: u32;
	let mut v805: u64;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v818: R<2>;
	let mut v463: u64;
	let mut v456: u64;
	let mut v457: u64;
	let mut v458: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v826: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v829: u32;
	let mut v836: u32;
	let mut v844: u64;
	let mut v846: u32;
	let mut v847: u32;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v464: u64;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v694: R<2>;
	let mut v698: R<2>;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v856: R<2>;
	let mut v470: u32;
	let mut v471: bool;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v722: u32;
	let mut v723: u32;
	let mut v724: u32;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v730: R<2>;
	let mut v481: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v483: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v522: bool;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v614: u64;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v620: u32;
	let mut v621: u32;
	let mut v628: u32;
	let mut v636: u64;
	let mut v639: u64;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v524: R<4>;
	let mut v585: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v648: u32;
	let mut v649: u32;
	let mut v656: u32;
	let mut v664: u64;
	let mut v666: R<4>;
	let mut v669: R<4>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v547: R<2>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v550: u32;
	let mut v551: u32;
	let mut v554: u64;
	let mut v557: u64;
	let mut v561: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v672: bool;
	let mut v673: u64;
	let mut v674: u64;
	let mut v573: u64;
	let mut v566: u64;
	let mut v567: u64;
	let mut v568: u64;
	let mut v569: u64;
	let mut v571: u64;
	let mut v680: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v691: R<2>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v581: R<2>;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(248u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v52)) {
			v72 = 0u32;
			'l3: loop {
				'b10: {
					v73 = any(&v9);
					if v73 {
						v83 = 0u32;
						'l9: loop {
							v84 = (cx.fp as u64).wrapping_add(12800);
							i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v47, v72, v83);
							v86 = (cx.fp as u64).wrapping_add(62976);
							core::ptr::copy((v86 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
							v88 = (cx.fp as u64).wrapping_add(57856);
							core::ptr::copy((v47 as u64) as *const u8, (v88 as u64) as *mut u8, 104);
							v90 = (cx.fp as u64).wrapping_add(57904);
							v91 = (((v90 as u64)) as *const u32).read_unaligned();
							i166dae677006f1fd(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v84, v91.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v83).wrapping_mul(128u32)));
							if v73 {
								v100 = v83.wrapping_add(1u32);
								if v73 {
									if ((v100 < 2u32)) {
										v83 = v100;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v73 {
					v108 = v72.wrapping_add(1u32);
					if v73 {
						if ((v108 < v52)) {
							v72 = v108;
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
	v76 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v77 = (v76 as u32);
	if ((v54 == 2u32)) {
		v116 = v77.wrapping_add(8u32);
		v119 = (((v116 & ((!3u32)))) as i64);
		v122 = (((a1.wrapping_add(((v116 as u64))) as u64)) as *const i32).read_unaligned();
		v126 = (v119.wrapping_add((((v122 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v150, v151, v152) = (v9, splat(0u32 as u32), v18);
		'l11: loop {
			v153 = any(&v150);
			if v153 {
				v156 = clt_r(v151, splat(v56 as u32));
				v157 = and_r(v150, v156);
				v158 = any(&v157);
				if v158 {
					v163 = add_r(add_r(splat(v126 as u32), mul_r(v151, splat(24u32 as u32))), splat(16u32 as u32));
					v166 = cat_w(and_r(v163, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v157, v163), 1);
					v173 = lo::<2, 4>(add64(v166, mul64(sx64(v169), splat64((8i64 as i64) as u64))));
					(v176, v177, v178) = (v157, splat(0u32 as u32), v152);
					'l34: loop {
						'b48: {
							v179 = any(&v176);
							if v179 {
								v186 = clt_r(v177, splat(v58 as u32));
								v187 = and_r(v176, v186);
								v188 = any(&v187);
								if v188 {
									v192 = add_r(v173, mul_r(v177, splat(64u32 as u32)));
									v193 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v193 as u64) as *mut u8, 104);
									v195 = (cx.fp as u64).wrapping_add(57896);
									v196 = (((v195 as u64)) as *const u32).read_unaligned();
									v197 = (cx.fp as u64).wrapping_add(57952);
									v198 = (((v197 as u64)) as *const u32).read_unaligned();
									v204 = add_r(splat(v196 as u32), mul_r(add_r(mul_r(add_r(mul_r(v151, splat(v198 as u32)), v177), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v205 = (cx.fp as u64).wrapping_add(68352);
									v206 = (words2(v204)[first(&v187) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v48, v206);
									v208 = (cx.fp as u64).wrapping_add(76800);
									core::ptr::copy((v208 as u64) as *const u8, (v205 as u64) as *mut u8, 88);
									v210 = (cx.fp as u64).wrapping_add(60416);
									i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v205, 4294967295u32);
									v212 = (cx.fp as u64).wrapping_add(88576);
									core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 248);
									v214 = (cx.fp as u64).wrapping_add(58368);
									i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v210);
									v216 = (cx.fp as u64).wrapping_add(86016);
									core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 64);
									v218 = (cx.fp as u64).wrapping_add(71168);
									core::ptr::copy((v214 as u64) as *const u8, (v218 as u64) as *mut u8, 64);
									v220 = (cx.fp as u64).wrapping_add(13568);
									core::ptr::copy((v218 as u64) as *const u8, (v220 as u64) as *mut u8, 64);
									v222 = (words2(v192)[first(&v187) & 7] as u32);
									v223 = (words2(v151)[first(&v187) & 7] as u32);
									v224 = (words2(v177)[first(&v187) & 7] as u32);
									v225 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v187, a1, v47, v222, v220, 0u32, v223, 0u32, v224, a2);
									v227 = ceq_r(v225, R([vdupq_n_u32(0); 2]));
									v228 = and_r(v187, v227);
									v229 = orr_r(v178, v228);
									v230 = bic_r(v187, v229);
									v231 = any(&v230);
									if v231 {
										v235 = bsl_r(v230, add_r(v177, splat(1u32 as u32)), v177);
										(v176, v177, v178) = (v230, v235, v229);
										continue 'l34;
									} else {
										v181 = v229;
										break 'b48;
									}
								} else {
									v181 = v178;
									break 'b48;
								}
							} else {
								v181 = v178;
								break 'b48;
							}
						}
						v182 = bic_r(v157, v181);
						v183 = any(&v182);
						if v183 {
							v239 = bsl_r(v182, add_r(v151, splat(1u32 as u32)), v151);
							(v150, v151, v152) = (v182, v239, v181);
							continue 'l11;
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
	} else {
		v128 = v77.wrapping_add(32u32);
		v129 = (!7u32);
		v131 = (((v128 & v129)) as i64);
		v134 = (((a1.wrapping_add(((v128 as u64))) as u64)) as *const i32).read_unaligned();
		v138 = (v131.wrapping_add((((v134 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v139 = v77.wrapping_add(40u32);
		v141 = (((v139 & v129)) as i64);
		v144 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const i32).read_unaligned();
		v148 = (v141.wrapping_add((((v144 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v242, v243, v244) = (v9, splat(0u32 as u32), v18);
		'l12: loop {
			'b29: {
				v245 = any(&v242);
				if v245 {
					v252 = clt_r(v243, splat(v56 as u32));
					v253 = and_r(v242, v252);
					v254 = any(&v253);
					if v254 {
						'b52: {
							v258 = add_r(splat(v138 as u32), mul_r(v243, splat(136u32 as u32)));
							if ((v54 == 3u32)) {
								'b49: {
									v262 = add_r(splat(v52 as u32), v243);
									v263 = (cx.fp as u64).wrapping_add(13824);
									v264 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v266 = (cx.fp as u64).wrapping_add(57896);
									v267 = (((v266 as u64)) as *const u32).read_unaligned();
									v268 = (cx.fp as u64).wrapping_add(57952);
									v269 = (((v268 as u64)) as *const u32).read_unaligned();
									v275 = add_r(splat(v267 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v269 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v276 = (cx.fp as u64).wrapping_add(17920);
									v277 = (words2(v275)[first(&v253) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v277);
									v279 = (cx.fp as u64).wrapping_add(61440);
									core::ptr::copy((v279 as u64) as *const u8, (v276 as u64) as *mut u8, 88);
									v281 = add_r(splat(v56 as u32), v262);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v283 = (((v266 as u64)) as *const u32).read_unaligned();
									v284 = (((v268 as u64)) as *const u32).read_unaligned();
									v291 = add_r(add_r(splat(v283 as u32), mul_r(add_r(mul_r(add_r(mul_r(v281, splat(v284 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
									v294 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v253, v291), 1);
									v295 = (cx.fp as u64).wrapping_add(15872);
									v296 = (words2(v294)[first(&v253) & 7] as u32);
									ia37d3c245088312f(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v276, v296);
									v298 = (cx.fp as u64).wrapping_add(81408);
									core::ptr::copy((v298 as u64) as *const u8, (v295 as u64) as *mut u8, 64);
									core::ptr::copy((v295 as u64) as *const u8, (v263 as u64) as *mut u8, 64);
									v301 = add_r(v258, splat(8u32 as u32));
									v302 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v302 == 5u32)) {
										v308 = 2u32;
										break 'b49;
									} else {
										v308 = 0u32;
										break 'b49;
									}
								}
								'b66: {
									v309 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v309 == 5u32)) {
										v314 = v262;
										break 'b66;
									} else {
										v314 = splat(0u32 as u32);
										break 'b66;
									}
								}
								v315 = (words2(v301)[first(&v253) & 7] as u32);
								v316 = (words2(v243)[first(&v253) & 7] as u32);
								v317 = (words2(v314)[first(&v253) & 7] as u32);
								v318 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, a1, v47, v315, v263, v308, v316, v317, 0u32, a2);
								v320 = ceq_r(v318, R([vdupq_n_u32(0); 2]));
								v321 = and_r(v253, v320);
								v322 = orr_r(v244, v321);
								v324 = v322;
								break 'b52;
							} else {
								if v254 {
									'b61: {
										v328 = (cx.fp as u64).wrapping_add(13568);
										v329 = (cx.fp as u64).wrapping_add(57856);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v331 = (cx.fp as u64).wrapping_add(57896);
										v332 = (((v331 as u64)) as *const u32).read_unaligned();
										v333 = (cx.fp as u64).wrapping_add(57952);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										v340 = add_r(splat(v332 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v334 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v341 = (cx.fp as u64).wrapping_add(68352);
										v342 = (words2(v340)[first(&v253) & 7] as u32);
										i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v48, v342);
										v344 = (cx.fp as u64).wrapping_add(76800);
										core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
										v346 = (cx.fp as u64).wrapping_add(60416);
										i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v341, 4294967295u32);
										v348 = (cx.fp as u64).wrapping_add(88576);
										core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
										v350 = (cx.fp as u64).wrapping_add(58368);
										i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v346);
										v352 = (cx.fp as u64).wrapping_add(86016);
										core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
										v354 = (cx.fp as u64).wrapping_add(71168);
										core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
										v356 = (cx.fp as u64).wrapping_add(15616);
										core::ptr::copy((v354 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
										core::ptr::copy((v356 as u64) as *const u8, (v328 as u64) as *mut u8, 64);
										v359 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v328 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
										v361 = (cx.fp as u64).wrapping_add(19712);
										core::ptr::copy((v328 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
										v363 = (cx.fp as u64).wrapping_add(22784);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v365 = (((v331 as u64)) as *const u32).read_unaligned();
										v366 = (((v333 as u64)) as *const u32).read_unaligned();
										v372 = add_r(splat(v365 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v366 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v373 = (cx.fp as u64).wrapping_add(25600);
										v374 = (words2(v372)[first(&v253) & 7] as u32);
										i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v374);
										v376 = (cx.fp as u64).wrapping_add(61440);
										core::ptr::copy((v376 as u64) as *const u8, (v373 as u64) as *mut u8, 88);
										core::ptr::copy((v373 as u64) as *const u8, (v363 as u64) as *mut u8, 88);
										v379 = i82514647f182f191(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v46, v56, v243);
										v380 = (v60 > 16u32);
										if v380 {
											v383 = (cx.fp as u64).wrapping_add(22792);
											v384 = (((v383 as u64)) as *const i64).read_unaligned();
											v385 = (((v363 as u64)) as *const i64).read_unaligned();
											v387 = bsl_r(v253, splat(if ((v384 >= v385)) { u32::MAX } else { 0 }), splat(if v380 { u32::MAX } else { 0 }));
											v390 = v387;
											break 'b61;
										} else {
											v390 = splat(if v380 { u32::MAX } else { 0 });
											break 'b61;
										}
									}
									'b73: {
										v391 = v390;
										v392 = and_r(v253, v391);
										v393 = (cx.fp as u64).wrapping_add(22792);
										v394 = (((base_on(&v392, (v393 as u64)) as u64)) as *const i64).read_unaligned();
										v395 = (v394 as u64);
										v396 = (((base_on(&v392, (v363 as u64)) as u64)) as *const i64).read_unaligned();
										v401 = and_r(v390, splat(if ((v395.wrapping_sub(((v396 as u64))) >= 262144u64)) { u32::MAX } else { 0 }));
										v402 = and_r(v253, v401);
										v403 = any(&v402);
										if v403 {
											'b77: {
												v405 = (cx.fp as u64).wrapping_add(29184);
												core::ptr::write_bytes((v405 as u64) as *mut u8, 0, 12);
												(((v405 as u64)) as *mut u32).write_unaligned(1u32);
												v408 = (cx.fp as u64).wrapping_add(29188);
												(((v408 as u64)) as *mut u32).write_unaligned(3u32);
												v410 = (cx.fp as u64).wrapping_add(29192);
												(((v410 as u64)) as *mut u32).write_unaligned(4u32);
												v412 = (cx.fp as u64).wrapping_add(29696);
												core::ptr::write_bytes((v412 as u64) as *mut u8, 0, 12);
												(((v412 as u64)) as *mut u32).write_unaligned(3u32);
												v415 = (cx.fp as u64).wrapping_add(29700);
												(((v415 as u64)) as *mut u32).write_unaligned(4u32);
												v417 = (cx.fp as u64).wrapping_add(29704);
												(((v417 as u64)) as *mut u32).write_unaligned(6u32);
												core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
												v420 = (((v331 as u64)) as *const u32).read_unaligned();
												v421 = (((v333 as u64)) as *const u32).read_unaligned();
												v427 = add_r(splat(v420 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v421 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
												v428 = (cx.fp as u64).wrapping_add(40448);
												v429 = (words2(v243)[first(&v402) & 7] as u32);
												v430 = (words2(v427)[first(&v402) & 7] as u32);
												i439b1f43e191ceca(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, a0, v429, 0u32, v60, v430);
												v432 = (cx.fp as u64).wrapping_add(80896);
												core::ptr::copy((v432 as u64) as *const u8, (v428 as u64) as *mut u8, 88);
												v434 = (cx.fp as u64).wrapping_add(32512);
												i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v428, 4294967295u32);
												v436 = (cx.fp as u64).wrapping_add(73216);
												core::ptr::copy((v436 as u64) as *const u8, (v434 as u64) as *mut u8, 248);
												v438 = (cx.fp as u64).wrapping_add(30464);
												i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v434);
												v440 = (cx.fp as u64).wrapping_add(70656);
												core::ptr::copy((v440 as u64) as *const u8, (v438 as u64) as *mut u8, 64);
												v442 = (cx.fp as u64).wrapping_add(57856);
												core::ptr::copy((v438 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
												v444 = (((v442 as u64)) as *const u32).read_unaligned();
												if ((v444 == 0u32)) {
													v463 = 0u64;
													break 'b77;
												} else {
													v456 = (cx.fp as u64).wrapping_add(57904);
													v457 = (((v456 as u64)) as *const u64).read_unaligned();
													v458 = (cx.fp as u64).wrapping_add(57912);
													v459 = (((v458 as u64)) as *const u64).read_unaligned();
													v461 = 8u64.wrapping_mul(v457.wrapping_add(v459));
													v463 = v461;
													break 'b77;
												}
											}
											'b86: {
												v464 = v463.wrapping_add(128u64);
												v465 = cne_r(v379, splat(0u32 as u32));
												v466 = v465;
												v467 = and_r(v402, v466);
												v468 = any(&v467);
												if v468 {
													v470 = (words2(v243)[first(&v467) & 7] as u32);
													v471 = i4aaa0816516746a5(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v467, a0, v470, v60);
													v472 = bsl_r(v467, splat(if v471 { u32::MAX } else { 0 }), v465);
													v475 = v472;
													break 'b86;
												} else {
													v475 = v465;
													break 'b86;
												}
											}
											(v477, v478, v479, v480) = (v402, splat(0u32 as u32), splat64(v464 as u64), splat(3u32 as u32));
											'l89: loop {
												'b95: {
													v481 = any(&v477);
													if v481 {
														v488 = clt_r(v478, splat(3u32 as u32));
														v489 = and_r(v477, v488);
														v490 = any(&v489);
														if v490 {
															'b101: {
																v493 = cgt_r(v478, splat(0u32 as u32));
																v495 = and_r(v493, ceq_r(v379, splat(0u32 as u32)));
																v496 = ceq_r(v478, splat(1u32 as u32));
																v501 = orr_r(v495, and_r(and_r(v496, cne_r(v379, splat(2u32 as u32))), v475));
																v502 = and_r(v489, v501);
																v503 = bic_r(v489, v502);
																v504 = bic_r(v503, v244);
																v505 = any(&v504);
																if v505 {
																	v509 = mul64(cat_w(v478, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v511 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v504, v478), 4);
																	(v519, v520, v521) = (v504, v511, splat64(0u64 as u64));
																	'l100: loop {
																		'b112: {
																			v522 = any(&v519);
																			if v522 {
																				v532 = ld_u32((0u64.wrapping_add((v412 as u64))) as *const u8, ix_on(v519, v478), 4);
																				v534 = clt_r(v520, v532);
																				v535 = and_r(v519, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b118: {
																						core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																						v540 = (((v331 as u64)) as *const u32).read_unaligned();
																						v541 = (((v333 as u64)) as *const u32).read_unaligned();
																						v547 = add_r(splat(v540 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v541 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v520), splat(128u32 as u32)));
																						v548 = (cx.fp as u64).wrapping_add(54272);
																						v549 = (words2(v243)[first(&v535) & 7] as u32);
																						v550 = (words2(v520)[first(&v535) & 7] as u32);
																						v551 = (words2(v547)[first(&v535) & 7] as u32);
																						i439b1f43e191ceca(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, a0, v549, v550, v60, v551);
																						core::ptr::copy((v432 as u64) as *const u8, (v548 as u64) as *mut u8, 88);
																						v554 = (cx.fp as u64).wrapping_add(46336);
																						i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v548, 4294967295u32);
																						core::ptr::copy((v436 as u64) as *const u8, (v554 as u64) as *mut u8, 248);
																						v557 = (cx.fp as u64).wrapping_add(44288);
																						i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v554);
																						core::ptr::copy((v440 as u64) as *const u8, (v557 as u64) as *mut u8, 64);
																						core::ptr::copy((v557 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
																						v561 = (((v442 as u64)) as *const u32).read_unaligned();
																						if ((v561 == 0u32)) {
																							v573 = 0u64;
																							break 'b118;
																						} else {
																							v566 = (cx.fp as u64).wrapping_add(57904);
																							v567 = (((v566 as u64)) as *const u64).read_unaligned();
																							v568 = (cx.fp as u64).wrapping_add(57912);
																							v569 = (((v568 as u64)) as *const u64).read_unaligned();
																							v571 = 8u64.wrapping_mul(v567.wrapping_add(v569));
																							v573 = v571;
																							break 'b118;
																						}
																					}
																					v576 = bsl_w(v535, add64(v521, splat64(v573.wrapping_add(128u64) as u64)), v521);
																					v577 = bic_r(v535, v244);
																					v578 = any(&v577);
																					if v578 {
																						v581 = bsl_r(v577, add_r(v520, splat(1u32 as u32)), v520);
																						(v519, v520, v521) = (v577, v581, v576);
																						continue 'l100;
																					} else {
																						v524 = v576;
																						break 'b112;
																					}
																				} else {
																					v524 = v521;
																					break 'b112;
																				}
																			} else {
																				v524 = v521;
																				break 'b112;
																			}
																		}
																		v526 = lt64(v524, v479);
																		v527 = and_r(v504, v526);
																		v528 = bsl_w(v527, v524, v479);
																		v529 = bsl_r(v527, v478, v480);
																		(v514, v515) = (v528, v529);
																		break 'b101;
																	}
																} else {
																	(v514, v515) = (v479, v480);
																	break 'b101;
																}
															}
															v516 = bic_r(v489, v244);
															v517 = any(&v516);
															if v517 {
																v585 = bsl_r(v516, add_r(v478, splat(1u32 as u32)), v478);
																(v477, v478, v479, v480) = (v516, v585, v514, v515);
																continue 'l89;
															} else {
																v483 = v515;
																break 'b95;
															}
														} else {
															v483 = v480;
															break 'b95;
														}
													} else {
														v483 = v480;
														break 'b95;
													}
												}
												v484 = bic_r(v402, v244);
												v485 = any(&v484);
												if v485 {
													core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
													v589 = (((v331 as u64)) as *const u32).read_unaligned();
													v590 = (((v333 as u64)) as *const u32).read_unaligned();
													v597 = add_r(add_r(splat(v589 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v590 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32));
													v600 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v484, v597), 1);
													v601 = cne_r(v600, splat(0u32 as u32));
													v602 = clt_r(v483, splat(3u32 as u32));
													v603 = ceq_r(v483, splat(1u32 as u32));
													v609 = and_r(v602, ceq_r(and_r(and_r(v603, cne_r(v379, splat(2u32 as u32))), v601), R([vdupq_n_u32(0); 2])));
													v610 = and_r(v484, v609);
													v611 = any(&v610);
													if v611 {
														'b113: {
															v614 = (cx.fp as u64).wrapping_add(43776);
															v617 = add64(splat64(v405 as u64), mul64(cat_w(v483, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v618 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
															v620 = (((v331 as u64)) as *const u32).read_unaligned();
															v621 = (((v333 as u64)) as *const u32).read_unaligned();
															v628 = (words2(add_r(splat(v620 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v621 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v618), splat(128u32 as u32))))[first(&v610) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v48, v628);
															core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
															i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v341, 4294967295u32);
															core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
															i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v346);
															core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
															v636 = (cx.fp as u64).wrapping_add(45824);
															core::ptr::copy((v354 as u64) as *const u8, (v636 as u64) as *mut u8, 64);
															core::ptr::copy((v636 as u64) as *const u8, (v614 as u64) as *mut u8, 64);
															v639 = (cx.fp as u64).wrapping_add(47872);
															v640 = v603;
															v641 = bic_r(v610, v640);
															v642 = any(&v641);
															if v642 {
																v645 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v641, v483), 4);
																v646 = add_r(v645, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																v648 = (((v331 as u64)) as *const u32).read_unaligned();
																v649 = (((v333 as u64)) as *const u32).read_unaligned();
																v656 = (words2(add_r(splat(v648 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v649 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v646), splat(128u32 as u32))))[first(&v641) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v48, v656);
																core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
																i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v341, 4294967295u32);
																core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
																i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v346);
																core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
																v664 = (cx.fp as u64).wrapping_add(49920);
																core::ptr::copy((v354 as u64) as *const u8, (v664 as u64) as *mut u8, 64);
																v666 = bsl_w(v641, splat64(v664 as u64), splat64(v614 as u64));
																v669 = v666;
																break 'b113;
															} else {
																v669 = splat64(v614 as u64);
																break 'b113;
															}
														}
														{ let f = l64(v669); core::ptr::copy(f[first(&v610) & 7] as *const u8, (v639 as u64) as *mut u8, 64); }
														v672 = (words2(cne_r(v483, splat(1u32 as u32)))[first(&v610) & 7] != 0);
														v673 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v614, v639, v672);
														v674 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v328, v328, false);
														if ((v673 < v674)) {
															core::ptr::copy((v614 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															core::ptr::copy((v639 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
															v680 = bsl_r(v610, bsl_r(v641, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v682 = ceq_r(v483, splat(0u32 as u32));
															v683 = bic_r(v610, v682);
															v685 = bsl_r(v610, bsl_r(v683, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v686 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															v687 = bsl_r(v610, v686, splat(0u32 as u32));
															v688 = ld_u32(base_on(&v641, 0u64.wrapping_add((v405 as u64))), ix_on(v641, v483), 4);
															v691 = bsl_r(v610, bsl_r(v641, add_r(v688, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
															(v448, v449, v450, v451) = (v680, v685, v687, v691);
															break 'b73;
														} else {
															(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b73;
														}
													} else {
														(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b73;
													}
												} else {
													(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b73;
												}
											}
										} else {
											(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b73;
										}
									}
									v452 = bic_r(v253, v244);
									v453 = any(&v452);
									if v453 {
										v694 = add_r(v258, splat(0u32 as u32));
										{ let i = words2(v694); stj_u32(v452, v448, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v698 = add_r(v258, splat(4u32 as u32));
										{ let i = words2(v698); stj_u32(v452, v449, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v703 = (words2(add_r(v258, splat(8u32 as u32)))[first(&v452) & 7] as u32);
										v704 = (words2(v243)[first(&v452) & 7] as u32);
										v705 = (words2(v450)[first(&v452) & 7] as u32);
										v706 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v452, a1, v47, v703, v359, 0u32, v704, v705, 0u32, a2);
										v708 = ceq_r(v706, R([vdupq_n_u32(0); 2]));
										v709 = and_r(v452, v708);
										v710 = orr_r(v244, v709);
										v711 = bic_r(v452, v710);
										v712 = any(&v711);
										if v712 {
											'b90: {
												v715 = cne_r(v448, splat(0u32 as u32));
												v716 = v715;
												v717 = and_r(v711, v716);
												v718 = any(&v717);
												if v718 {
													v722 = (words2(add_r(v258, splat(72u32 as u32)))[first(&v717) & 7] as u32);
													v723 = (words2(v243)[first(&v717) & 7] as u32);
													v724 = (words2(v451)[first(&v717) & 7] as u32);
													v725 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v717, a1, v47, v722, v361, 0u32, v723, v724, 0u32, a2);
													v727 = bsl_r(v717, ceq_r(v725, R([vdupq_n_u32(0); 2])), v715);
													v730 = v727;
													break 'b90;
												} else {
													v730 = v715;
													break 'b90;
												}
											}
											v731 = v730;
											v732 = and_r(v711, v731);
											v733 = orr_r(v710, v732);
											v324 = v733;
											break 'b52;
										} else {
											v324 = v710;
											break 'b52;
										}
									} else {
										v324 = v244;
										break 'b52;
									}
								} else {
									v324 = v244;
									break 'b52;
								}
							}
						}
						v325 = bic_r(v253, v324);
						v326 = any(&v325);
						if v326 {
							v736 = bsl_r(v325, add_r(v243, splat(1u32 as u32)), v243);
							(v242, v243, v244) = (v325, v736, v324);
							continue 'l12;
						} else {
							v247 = v324;
							break 'b29;
						}
					} else {
						v247 = v244;
						break 'b29;
					}
				} else {
					v247 = v244;
					break 'b29;
				}
			}
			v248 = bic_r(v9, v247);
			v249 = any(&v248);
			if v249 {
				(v741, v742, v743) = (v248, splat(0u32 as u32), v247);
				'l45: loop {
					v744 = any(&v741);
					if v744 {
						v747 = clt_r(v742, splat(v52 as u32));
						v748 = and_r(v741, v747);
						v749 = any(&v748);
						if v749 {
							'b76: {
								v753 = add_r(splat(v148 as u32), mul_r(v742, splat(200u32 as u32)));
								v754 = add_r(v753, splat(8u32 as u32));
								v755 = (cx.fp as u64).wrapping_add(57856);
								core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
								v757 = (cx.fp as u64).wrapping_add(57904);
								v758 = (((v757 as u64)) as *const u32).read_unaligned();
								v759 = mul_r(splat(2u32 as u32), v742);
								v762 = add_r(splat(v758 as u32), mul_r(add_r(v759, splat(0u32 as u32)), splat(128u32 as u32)));
								v763 = (cx.fp as u64).wrapping_add(68352);
								v764 = (words2(v762)[first(&v748) & 7] as u32);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v48, v764);
								v766 = (cx.fp as u64).wrapping_add(76800);
								core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
								v768 = (cx.fp as u64).wrapping_add(60416);
								i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v763, 4294967295u32);
								v770 = (cx.fp as u64).wrapping_add(88576);
								core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
								v772 = (cx.fp as u64).wrapping_add(58368);
								i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v768);
								v774 = (cx.fp as u64).wrapping_add(86016);
								core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
								v776 = (cx.fp as u64).wrapping_add(71168);
								core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
								v778 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v776 as u64) as *const u8, (v778 as u64) as *mut u8, 64);
								v780 = (words2(v754)[first(&v748) & 7] as u32);
								v781 = (words2(v742)[first(&v748) & 7] as u32);
								v782 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v748, a1, v47, v780, v778, 1u32, v781, 0u32, 0u32, a2);
								v784 = ceq_r(v782, R([vdupq_n_u32(0); 2]));
								v785 = and_r(v748, v784);
								v786 = orr_r(v743, v785);
								v787 = bic_r(v748, v786);
								v788 = any(&v787);
								if v788 {
									v791 = add_r(v753, splat(72u32 as u32));
									core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
									v793 = (((v757 as u64)) as *const u32).read_unaligned();
									v797 = (words2(add_r(splat(v793 as u32), mul_r(add_r(v759, splat(1u32 as u32)), splat(128u32 as u32))))[first(&v787) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v48, v797);
									core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
									i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v763, 4294967295u32);
									core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
									i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v768);
									core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
									core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
									v805 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v776 as u64) as *const u8, (v805 as u64) as *mut u8, 64);
									v807 = (words2(v791)[first(&v787) & 7] as u32);
									v808 = (words2(v742)[first(&v787) & 7] as u32);
									v809 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v787, a1, v47, v807, v805, 1u32, v808, 1u32, 0u32, a2);
									v811 = ceq_r(v809, R([vdupq_n_u32(0); 2]));
									v812 = and_r(v787, v811);
									v813 = orr_r(v786, v812);
									v814 = bic_r(v787, v813);
									v815 = any(&v814);
									if v815 {
										v822 = add_r(v753, splat(136u32 as u32));
										v824 = add_r(splat(v56.wrapping_add(v62) as u32), v742);
										core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
										v826 = (cx.fp as u64).wrapping_add(57896);
										v827 = (((v826 as u64)) as *const u32).read_unaligned();
										v828 = (cx.fp as u64).wrapping_add(57952);
										v829 = (((v828 as u64)) as *const u32).read_unaligned();
										v836 = (words2(add_r(splat(v827 as u32), mul_r(add_r(mul_r(add_r(mul_r(v824, splat(v829 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))))[first(&v814) & 7] as u32);
										i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v48, v836);
										core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
										i6ed44480cb31df22(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v763, 4294967295u32);
										core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
										i58c0dbe0bcd269c4(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v768);
										core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
										core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
										v844 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v776 as u64) as *const u8, (v844 as u64) as *mut u8, 64);
										v846 = (words2(v822)[first(&v814) & 7] as u32);
										v847 = (words2(v824)[first(&v814) & 7] as u32);
										v848 = ib2498bee15f97922(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v814, a1, v47, v846, v844, 0u32, v847, 0u32, 0u32, a2);
										v850 = ceq_r(v848, R([vdupq_n_u32(0); 2]));
										v851 = and_r(v814, v850);
										v852 = orr_r(v813, v851);
										v818 = v852;
										break 'b76;
									} else {
										v818 = v813;
										break 'b76;
									}
								} else {
									v818 = v786;
									break 'b76;
								}
							}
							v819 = bic_r(v748, v818);
							v820 = any(&v819);
							if v820 {
								v856 = bsl_r(v819, add_r(v742, splat(1u32 as u32)), v742);
								(v741, v742, v743) = (v819, v856, v818);
								continue 'l45;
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
	}
}

/// `wave_semi_write_items_inner`, called.
pub(super) unsafe fn i87bf6816d31e2c19(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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

/// `rr_view`, called.
pub(super) unsafe fn i87dee815de6aeb53(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i265d843bc3e3371d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v49, a1, v53);
		return ;
	}
}

/// `merge_encruns_items_inner`, called.
pub(super) unsafe fn i87e14cdcb30babb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i6394fcbe72c4f0c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `replaced_one`, called.
pub(super) unsafe fn i87f2f0ad4d3c62d8(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v74: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v94: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v106: bool;
	let mut v102: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v231: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v239: bool;
	let mut v311: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v233: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v139: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v256: R<2>;
	let mut v328: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v262: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v383: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v334: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v268: bool;
	let mut v264: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v385: u32;
	let mut v390: R<2>;
	let mut v392: u64;
	let mut v393: R<2>;
	let mut v340: bool;
	let mut v336: R<2>;
	let mut v377: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v406: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v301: R<2>;
	let mut v373: R<2>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 2]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v61 = fla((cx.fp as u64).wrapping_add(19456), 368);
									i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v39, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v39, 368);
									v66 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, a0, a1, v70, a2, a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(a7, v71);
																					v127 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, a1, v70);
																					v128 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, v127);
																					v130 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v122, 80);
																					v132 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, v128, v70, v105);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a6, v126, v105, v132);
																					v134 = bic_r(v122, v28);
																					v135 = any(&v134);
																					if v135 {
																						v139 = bsl_r(v134, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v134, v139);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(a7, v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words2(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, a6, v109, (-1i64 as i32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v142 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v143 = bsl_r(v95, v142, v70);
														(v69, v70, v71) = (v95, v143, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a2, a3, v156);
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, v156, v157);
											if v51 {
												v175 = v156.wrapping_add(1u32);
												if v51 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							{ let i = words2(v162); stj_u32(v50, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v154;
					break 'b5;
				} else {
					if v51 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v50, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v50, 368);
						v189 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v183);
						(v192, v193, v194, v195) = (v50, v189, v49, v48);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											v219 = bsl_r(v214, v218, v193);
											(v192, v193, v194, v195) = (v214, v219, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v50, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v225 = fla((cx.fp as u64).wrapping_add(31232), 368);
										i5e311af68d4aa602(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v229 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v236, v237, v238) = (v200, v229, splat(0u32 as u32));
										'l64: loop {
											v239 = any(&v236);
											if v239 {
												v242 = cne_r(v237, splat(4294967295u32 as u32));
												v243 = and_r(v236, v242);
												v244 = any(&v243);
												if v244 {
													'b88: {
														v247 = i5850891c159d2203(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v243, a0, a1, v237, a2, a3, a5);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = any(&v249);
														if v250 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v266, v267) = (v249, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v268 = any(&v266);
																			if v268 {
																				v283 = clt_r(v267, splat(a4 as u32));
																				v284 = and_r(v266, v283);
																				v285 = any(&v284);
																				if v285 {
																					v288 = add_r(a7, v238);
																					v289 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, a1, v237);
																					v290 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, v289);
																					v292 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v284, 80);
																					v294 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, v290, v237, v267);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v284, a6, v288, v267, v294);
																					v296 = bic_r(v284, v198);
																					v297 = any(&v296);
																					if v297 {
																						v301 = bsl_r(v296, add_r(v267, splat(1u32 as u32)), v267);
																						(v266, v267) = (v296, v301);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v270 = bic_r(v249, v198);
																		v271 = add_r(a7, v238);
																		v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v274 = mul_r(splat(4u32 as u32), v271);
																		{ let i = words2(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v270, a6, v271, (-1i64 as i32));
																		v262 = v270;
																		break 'b96;
																	}
																} else {
																	v262 = v249;
																	break 'b96;
																}
															}
															v264 = bsl_r(v262, add_r(v238, splat(1u32 as u32)), v238);
															v256 = v264;
															break 'b88;
														} else {
															v256 = v238;
															break 'b88;
														}
													}
													v257 = bic_r(v243, v198);
													v258 = any(&v257);
													if v258 {
														v304 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v257, v183);
														v305 = bsl_r(v257, v304, v237);
														(v236, v237, v238) = (v257, v305, v256);
														continue 'l64;
													} else {
														v233 = v256;
														break 'b77;
													}
												} else {
													v233 = v238;
													break 'b77;
												}
											} else {
												v233 = v238;
												break 'b77;
											}
										}
									} else {
										v231 = i43ae2ce8a0ee6715(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1);
										(v308, v309, v310) = (v200, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v311 = any(&v308);
											if v311 {
												v314 = clt_r(v309, v231);
												v315 = and_r(v308, v314);
												v316 = any(&v315);
												if v316 {
													'b94: {
														v319 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v315, a0, a1, v309);
														v320 = v319;
														v321 = and_r(v315, v320);
														v322 = any(&v321);
														if v322 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v338, v339) = (v321, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v340 = any(&v338);
																			if v340 {
																				v355 = clt_r(v339, splat(a4 as u32));
																				v356 = and_r(v338, v355);
																				v357 = any(&v356);
																				if v357 {
																					v360 = add_r(a7, v310);
																					v361 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, a1, v309);
																					v362 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, v361);
																					v364 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v356, 80);
																					v366 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, v362, v309, v339);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v356, a6, v360, v339, v366);
																					v368 = bic_r(v356, v198);
																					v369 = any(&v368);
																					if v369 {
																						v373 = bsl_r(v368, add_r(v339, splat(1u32 as u32)), v339);
																						(v338, v339) = (v368, v373);
																						continue 'l102;
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			} else {
																				break 'b118;
																			}
																		}
																		v342 = bic_r(v321, v198);
																		v343 = add_r(a7, v310);
																		v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v346 = mul_r(splat(4u32 as u32), v343);
																		{ let i = words2(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v342, a6, v343, (-1i64 as i32));
																		v334 = v342;
																		break 'b103;
																	}
																} else {
																	v334 = v321;
																	break 'b103;
																}
															}
															v336 = bsl_r(v334, add_r(v310, splat(1u32 as u32)), v310);
															v328 = v336;
															break 'b94;
														} else {
															v328 = v310;
															break 'b94;
														}
													}
													v329 = bic_r(v315, v198);
													v330 = any(&v329);
													if v330 {
														v377 = bsl_r(v329, add_r(v309, splat(1u32 as u32)), v309);
														(v308, v309, v310) = (v329, v377, v328);
														continue 'l65;
													} else {
														v233 = v328;
														break 'b77;
													}
												} else {
													v233 = v310;
													break 'b77;
												}
											} else {
												v233 = v310;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v201 {
												if ((0u32 < a4)) {
													v385 = 0u32;
													'l108: loop {
														v386 = add_r(a7, v233);
														v387 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v385);
														i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v386, v385, v387);
														if v201 {
															v406 = v385.wrapping_add(1u32);
															if v201 {
																if ((v406 < a4)) {
																	v385 = v406;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v390 = add_r(a7, v233);
										v392 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v393 = mul_r(splat(4u32 as u32), v390);
										{ let i = words2(v393); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v392 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v390, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v383 = bsl_r(v200, add_r(v233, splat(1u32 as u32)), v199);
								v43 = v383;
								break 'b5;
							} else {
								v43 = v199;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

/// `state_live`, called.
pub(super) unsafe fn i87faf9ee31bfc8ab(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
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
		v5 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i61b3b8fe66304199(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, a2);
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

/// `drop_parts_clear_items`'s chunk of every lane.
pub(super) unsafe fn i8806d9968168d6d3(cx: Cx) {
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
	i3ca019d6371db3f5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

