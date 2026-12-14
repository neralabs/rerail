//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `merge_places_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia6d16a5bbd0d0541(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i9e2797c0f2039d62(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia6dafc6abcd81a68(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v9: u64;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = ie9cd2ab1d952886c(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i3250ec264c837c38(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `po_kind`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia72fdb3431f7f5bf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = clt_r(a2, splat(64u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v18);
		v21 = any(&v19);
		if v21 {
			v24 = v15.wrapping_add(1712u32).wrapping_add(1688u32);
			v26 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), a2));
			v29 = ldg_u64_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v19, v26), 1);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v20);
		if v33 {
			v35 = a1.wrapping_add(72u64);
			v36 = i85764ab860eef761(cx, fp.wrapping_add(11776), v20, a0, a1, a2);
			v37 = i481f256c10a60880(cx, fp.wrapping_add(11776), v20, a0, v16, v35, v36);
			v38 = bsl_w(v20, v37, v32);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v32;
			break 'b6;
		}
	}
	return v41;
}

/// `ix_less`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia7b81a2a0997194b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = { let w0 = words2(a1); let w1 = words2(v19); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v21 = lda_u32(v18, v0);
		v22 = { let w0 = words2(a2); let w1 = words2(v21); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i9ad522aaee75f25e(cx, fp.wrapping_add(12288), v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i8739bd84fea7162e(cx, fp.wrapping_add(12288), v34, v45, ({ let w0 = words2(a1); let w1 = words2(v46); let mut _o = [0u32; 8]; let mut _m = bits(&v34); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), v44);
					v49 = lda_u32(v18, v34);
					v51 = i8739bd84fea7162e(cx, fp.wrapping_add(12288), v34, v45, ({ let w0 = words2(a2); let w1 = words2(v49); let mut _o = [0u32; 8]; let mut _m = bits(&v34); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 2])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i8739bd84fea7162e(cx, fp.wrapping_add(12288), v110, v123, ({ let w0 = words2(a1); let w1 = words2(v124); let mut _o = [0u32; 8]; let mut _m = bits(&v110); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), v122);
										v127 = lda_u32(v18, v110);
										v129 = i8739bd84fea7162e(cx, fp.wrapping_add(12288), v110, v123, ({ let w0 = words2(a2); let w1 = words2(v127); let mut _o = [0u32; 8]; let mut _m = bits(&v110); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
					v162 = lo::<2, 4>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia7c6a77e1f9984db(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i4101ca33d222d551(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_ixplaces_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia7e1e6eda0a507b1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v60: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u32;
	'b3: {
		v1 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(54272);
		i3e5a1de908f58da4(cx, fp.wrapping_add(34304), v1, a0, a1, a2, false, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v1, a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(37376);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(34304), v1, v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v1, a0, v22);
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v1, a0, v25);
		v27 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (fp as u64).wrapping_add(25600);
		v33 = (fp as u64).wrapping_add(48128);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(34304), v1, v26, v9, v31, v32.wrapping_sub(v33));
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v37 = (((v27 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v39 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(32256);
			v44 = (fp as u64).wrapping_add(44032);
			ibfb62eabf996964c(cx, fp.wrapping_add(34304), v1, v9, v43.wrapping_sub(v44));
			v47 = (((v43 as u64)) as *const u32).read_unaligned();
			v48 = (fp as u64).wrapping_add(33024);
			ibfb62eabf996964c(cx, fp.wrapping_add(34304), v1, v9, v48.wrapping_sub(v44));
			v52 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v53 = v47.wrapping_add(v52);
			core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v55 = (((v27 as u64)) as *const u64).read_unaligned();
			v57 = (((v55.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v58 = v53.wrapping_mul(v57);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia8275671f166f115(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i49aa2dd08613a2bb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia84d1ad14cc2ef45(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
	v15 = add_r(splat(376u32 as u32), a2);
	v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
	v21 = cne_r(v18, splat(0u32 as u32));
	v22 = and_r(v0, v21);
	v23 = bic_r(v0, v21);
	v24 = (a1 as u64);
	v29 = lda_u64_o(add64(splat64(a0 as u64), add64(v14, splat64(8u64.wrapping_mul(v24) as u64))), v22);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v14, splat64(4u64.wrapping_mul(v24) as u64))), v23);
	return bsl_w(v23, sx64(v34), v29);
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia86cd8715100c7b5(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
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
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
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
			if v59 {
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
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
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
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `runs_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia8bade4ff0fb73ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v27: i64;
	let mut v37: i64;
	let mut v34: i32;
	let mut v35: i64;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v18 as u32)) != 0u32)) {
			v27 = (((a0.wrapping_add(((v14.wrapping_add(8u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const i64).read_unaligned();
			v37 = v27;
			break 'b3;
		} else {
			v34 = (((a0.wrapping_add(((v14.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const i32).read_unaligned();
			v35 = (v34 as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wv_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia91bcaf865a83205(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v63: R<2>;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: R<4>;
	let mut v86: u64;
	let mut v90: u32;
	let mut v92: R<4>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v101: u32;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i15e3c223888abed2(cx, fp.wrapping_add(11776), v1, a1, v28, a11);
		v30 = i557dba00870bbfe1(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = i50c276257e92f9f4(cx, fp.wrapping_add(12800), v33, a1, v29);
			v41 = v40;
			v42 = bic_r(v33, v41);
			v44 = sub_r(v39, bsl_r(v42, splat(0u32 as u32), splat(1u32 as u32)));
			v45 = add_r(a8, splat(8u32 as u32));
			v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v45), 1);
			v49 = i50c276257e92f9f4(cx, fp.wrapping_add(12800), v33, a1, a8);
			v50 = v49;
			v51 = bic_r(v33, v50);
			v55 = bsl_r(v33, ceq_r(v44, sub_r(v48, bsl_r(v51, splat(0u32 as u32), splat(1u32 as u32)))), v31);
			(v58, v59, v60) = (v1, 0u32, v55);
			break 'b3;
		} else {
			(v58, v59, v60) = (v1, 0u32, v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v61 = any(&v58);
			if v61 {
				v65 = add_r(a8, splat(8u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v58, v65), 1);
				v69 = i50c276257e92f9f4(cx, fp.wrapping_add(12800), v58, a1, a8);
				v70 = v69;
				v71 = bic_r(v58, v70);
				v76 = and_r(clt_r(splat(v59 as u32), sub_r(v68, bsl_r(v71, splat(0u32 as u32), splat(1u32 as u32)))), v60);
				v77 = and_r(v58, v76);
				v78 = any(&v77);
				if v78 {
					v81 = (fp as u64).wrapping_add(21248);
					v82 = (fp as u64).wrapping_add(58880);
					v83 = v81.wrapping_sub(v82);
					i32ac44ef0875a4aa(cx, fp.wrapping_add(31232), v77, a0, a1, a2, a3, a4, a5, a6, v83);
					v85 = fla((fp as u64).wrapping_add(21248), 296);
					v86 = (l64(v85)[first(&v77) & 7] as u64);
					core::ptr::copy((v86 as u64) as *const u8, (v81 as u64) as *mut u8, 296);
					v90 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v59)));
					v92 = i50659ddda3f6bcc1(cx, fp.wrapping_add(31232), v77, v81, a7, add_r(a8, splat(v90 as u32)));
					i32ac44ef0875a4aa(cx, fp.wrapping_add(31232), v77, a0, a1, a2, a3, a4, a5, a6, v83);
					core::ptr::copy((v86 as u64) as *const u8, (v81 as u64) as *mut u8, 296);
					v96 = i50659ddda3f6bcc1(cx, fp.wrapping_add(31232), v77, v81, a10, add_r(v29, splat(v90 as u32)));
					v98 = bsl_r(v77, eq64(v92, v96), v60);
					if v78 {
						v101 = v59.wrapping_add(1u32);
						(v58, v59, v60) = (v77, v101, v98);
						continue 'l3;
					} else {
						v63 = v98;
						break 'b8;
					}
				} else {
					v63 = v60;
					break 'b8;
				}
			} else {
				v63 = v60;
				break 'b8;
			}
		}
		return v63;
	}
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia96ef1083aa9c3e2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v11: R<2>;
	let mut v34: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: bool;
	let mut v77: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v104: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: u64;
	let mut v112: u64;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v118: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v175: R<2>;
	let mut v134: u32;
	let mut v136: u64;
	let mut v145: i64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: bool;
	let mut v184: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v232: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v233: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v239: bool;
	let mut v235: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v255: u32;
	let mut v473: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: bool;
	let mut v298: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v266: u64;
	let mut v270: u64;
	let mut v313: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v275: i64;
	let mut v276: u64;
	let mut v277: u64;
	let mut v281: u64;
	let mut v283: i64;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v457: u32;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: bool;
	let mut v330: bool;
	let mut v332: bool;
	let mut v337: u32;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v345: u32;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v343: R<2>;
	let mut v334: R<2>;
	let mut v351: R<2>;
	let mut v335: R<2>;
	let mut v353: R<2>;
	let mut v354: u32;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v367: u32;
	let mut v368: bool;
	let mut v358: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v403: R<2>;
	let mut v379: u64;
	let mut v383: u16;
	let mut v384: u32;
	let mut v386: u64;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v409: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v398: u32;
	let mut v449: u32;
	let mut v434: u32;
	let mut v420: R<4>;
	let mut v414: R<4>;
	let mut v415: u32;
	let mut v421: R<4>;
	let mut v428: u32;
	let mut v432: R<2>;
	let mut v416: i64;
	let mut v418: R<4>;
	let mut v440: u32;
	let mut v443: u32;
	v11 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(17920);
	ib3902fc347b9622f(cx, fp.wrapping_add(9216), v11, a0, a1, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(512), 80);
	v57 = (l64(v56)[first(&v11) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v60 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = (((v52.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v64 = (((v52.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v66 = (((v52.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v68 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v70 = (((v52.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v72 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v74 = (((v52.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v76 = ((((v52.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v77 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v77 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v72);
	v83 = a0.wrapping_add(328u64);
	(((v83 as u64)) as *mut u32).write_unaligned(v68);
	v85 = a0.wrapping_add(332u64);
	(((v85 as u64)) as *mut u32).write_unaligned(v70);
	v87 = a0.wrapping_add(320u64);
	(((v87 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v70 == v68)) {
		return ;
	} else {
		'b7: {
			v92 = a0.wrapping_add(304u64);
			v93 = (((v92 as u64)) as *const u32).read_unaligned();
			if ((v93 == 0u32)) {
				v97 = (((a0.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				if ((v97 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v76 {
			v104 = (((v92 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				return ;
			} else {
				'b17: {
					v111 = a0.wrapping_add(280u64);
					v112 = (((v111 as u64)) as *const u64).read_unaligned();
					if ((((((v112.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v118 = (((v111 as u64)) as *const u64).read_unaligned();
						v126 = (((v60.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v118.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v129 = v126;
						break 'b17;
					} else {
						v129 = 0u64;
						break 'b17;
					}
				}
				if ((v129 == 0u64)) {
					return ;
				} else {
					v134 = (((v60.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v87 as u64)) as *mut u32).write_unaligned(3u32);
					v136 = a0.wrapping_add(352u64);
					(((v136 as u64)) as *mut u64).write_unaligned(v129.wrapping_add(4u64.wrapping_mul((((v134 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v145 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(9216), v11, a0, 0u32);
					v156 = (((v60.wrapping_add(((v129.wrapping_add(4u64.wrapping_mul(((((((((((v145 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v134)) as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v156);
					v159 = (((v60.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v159);
					return ;
				}
			}
		} else {
			'b16: {
				v107 = (((v92 as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				if v108 {
					v162 = i8f5ee678785347ee(cx, fp.wrapping_add(9216), v11, a0, a1);
					v163 = ceq_r(v162, R([vdupq_n_u32(0); 2]));
					v166 = v163;
					break 'b16;
				} else {
					v166 = splat(if v108 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
			'b22: {
				v167 = v166;
				v168 = and_r(v11, v167);
				v169 = any(&v168);
				if v169 {
					v171 = (((v83 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v171);
					v175 = v168;
					break 'b22;
				} else {
					v175 = v34;
					break 'b22;
				}
			}
			v176 = bic_r(v11, v175);
			v177 = any(&v176);
			if v177 {
				v179 = i487b177c95e3184a(cx, fp.wrapping_add(9216), v176, a0, v52);
				if v179 {
					return ;
				} else {
					if v177 {
						v184 = (((v92 as u64)) as *const u32).read_unaligned();
						if ((v184 == 0u32)) {
							return ;
						} else {
							if v177 {
								(v192, v193) = (v176, splat(0u32 as u32));
								'l33: loop {
									'b38: {
										v194 = any(&v192);
										if v194 {
											'b39: {
												v196 = (((v92 as u64)) as *const u32).read_unaligned();
												v197 = clt_r(v193, splat(v196 as u32));
												v199 = and_r(v197, clt_r(v193, splat(v74 as u32)));
												v200 = v199;
												v201 = and_r(v192, v200);
												v202 = any(&v201);
												if v202 {
													v207 = ld_u8((0u64.wrapping_add((v62 as u64))) as *const u8, ix_on(v201, v193), 1);
													v208 = v207;
													v210 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
													v217 = bsl_r(v201, ceq_r(v208, and_r((lo::<2, 4>(shrv64(splat64(v210 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v193), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v199);
													v220 = v217;
													break 'b39;
												} else {
													v220 = v199;
													break 'b39;
												}
											}
											v221 = v220;
											v222 = and_r(v192, v221);
											v223 = any(&v222);
											if v223 {
												v226 = bsl_r(v222, add_r(v193, splat(1u32 as u32)), v193);
												v227 = bic_r(v222, v175);
												(v192, v193) = (v227, v226);
												continue 'l33;
											} else {
												(v230, v231, v232) = (v176, 0u32, v175);
												break 'b38;
											}
										} else {
											(v230, v231, v232) = (v176, 0u32, v175);
											break 'b38;
										}
									}
									'l38: loop {
										'b46: {
											v233 = any(&v230);
											if v233 {
												'b47: {
													v239 = (v231 < 2u32);
													if v239 {
														v242 = (((v92 as u64)) as *const u32).read_unaligned();
														v244 = bsl_r(v230, clt_r(v193, splat(v242 as u32)), splat(if v239 { u32::MAX } else { 0 }));
														v247 = v244;
														break 'b47;
													} else {
														v247 = splat(if v239 { u32::MAX } else { 0 });
														break 'b47;
													}
												}
												v248 = v247;
												v249 = and_r(v230, v248);
												v250 = any(&v249);
												if v250 {
													'b73: {
														'b59: {
															if ((v231 == 1u32)) {
																v255 = (((v92 as u64)) as *const u32).read_unaligned();
																if ((v255 == 1u32)) {
																	if ((v64 != 0u64)) {
																		if ((v66 != 2u32)) {
																			v266 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v270 = i11c2925552d746c7(cx, fp.wrapping_add(9216), v249, v64, ((((v266.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			if ((v270 != 0u64)) {
																				v275 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(9216), v249, a0, 0u32);
																				v276 = (fp as u64).wrapping_add(6400);
																				v277 = (fp as u64).wrapping_add(10752);
																				i69cb85b2f9f096ba(cx, fp.wrapping_add(9216), v249, v270, v275, v276.wrapping_sub(v277));
																				(((v87 as u64)) as *mut u32).write_unaligned(5u32);
																				v281 = a0.wrapping_add(340u64);
																				v283 = (v270.wrapping_add(136u64) as i64);
																				(((v281 as u64)) as *mut u32).write_unaligned(((v283.wrapping_sub(((v64 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
																				v289 = fla((fp as u64).wrapping_add(6400), 8);
																				v290 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
																				(((v83 as u64)) as *mut u32).write_unaligned((words2(v290)[last(&v249)] as u32));
																				v292 = fla((fp as u64).wrapping_add(6404), 8);
																				v293 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
																				(((v85 as u64)) as *mut u32).write_unaligned((words2(v293)[last(&v249)] as u32));
																				v295 = orr_r(v232, v249);
																				v298 = v295;
																				break 'b73;
																			} else {
																				break 'b59;
																			}
																		} else {
																			break 'b59;
																		}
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
														if v250 {
															'b76: {
																v302 = (fp as u64).wrapping_add(9216);
																core::ptr::copy((v52 as u64) as *const u8, (v302 as u64) as *mut u8, 80);
																v304 = (fp as u64).wrapping_add(9280);
																v305 = ((((v304 as u64)) as *const u8).read_unaligned() != 0);
																if v305 {
																	v313 = 0u32;
																	break 'b76;
																} else {
																	v309 = (((v302 as u64)) as *const u64).read_unaligned();
																	v311 = (((v309.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v313 = v311;
																	break 'b76;
																}
															}
															if v250 {
																if ((0u32 < v313)) {
																	(v315, v316, v317) = (v249, 0u32, v232);
																	'l83: loop {
																		'b92: {
																			v318 = ia9a44d6e349543dd(cx, fp.wrapping_add(9216), v315, v52, v316);
																			v320 = (((base_on(&v315, (v318.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
																			v322 = (((base_on(&v315, (v318.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
																			v323 = (v231 == 0u32);
																			if v323 {
																				'b90: {
																					v330 = (v322 == 2u32);
																					if v330 {
																						v337 = (((base_on(&v315, (v92 as u64)) as u64)) as *const u32).read_unaligned();
																						v339 = bsl_r(v315, splat(if ((v320 >= v337)) { u32::MAX } else { 0 }), splat(if v330 { u32::MAX } else { 0 }));
																						v342 = v339;
																						break 'b90;
																					} else {
																						v342 = splat(if v330 { u32::MAX } else { 0 });
																						break 'b90;
																					}
																				}
																				v343 = and_r(v342, splat(1));
																				v334 = v343;
																				break 'b92;
																			} else {
																				'b91: {
																					v332 = (v322 == 0u32);
																					if v332 {
																						v345 = (((base_on(&v315, (v92 as u64)) as u64)) as *const u32).read_unaligned();
																						v347 = bsl_r(v315, splat(if ((v320 == v345)) { u32::MAX } else { 0 }), splat(if v332 { u32::MAX } else { 0 }));
																						v350 = v347;
																						break 'b91;
																					} else {
																						v350 = splat(if v332 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v351 = and_r(v350, splat(1));
																				v334 = v351;
																				break 'b92;
																			}
																		}
																		v335 = cne_r(v334, R([vdupq_n_u32(0); 2]));
																		(v353, v354, v355) = (v315, 0u32, v335);
																		'l93: loop {
																			'b98: {
																				v356 = any(&v353);
																				if v356 {
																					'b99: {
																						v367 = (((v92 as u64)) as *const u32).read_unaligned();
																						v368 = (v354 < v367);
																						if v368 {
																							v371 = bsl_r(v353, v355, splat(if v368 { u32::MAX } else { 0 }));
																							v374 = v371;
																							break 'b99;
																						} else {
																							v374 = splat(if v368 { u32::MAX } else { 0 });
																							break 'b99;
																						}
																					}
																					v375 = v374;
																					v376 = and_r(v353, v375);
																					v377 = any(&v376);
																					if v377 {
																						v379 = v318.wrapping_add(8u64);
																						v383 = (((v379.wrapping_add(((2u32.wrapping_mul(v354) as u64))) as u64)) as *const u16).read_unaligned();
																						v384 = (v383 as u32);
																						v386 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v393 = bsl_r(v376, splat(if ((v384 == ((((v386.wrapping_shr(((4u32.wrapping_mul(v354) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v355);
																						v394 = bic_r(v376, v317);
																						v395 = any(&v394);
																						if v395 {
																							v398 = v354.wrapping_add(1u32);
																							(v353, v354, v355) = (v394, v398, v393);
																							continue 'l93;
																						} else {
																							v358 = v393;
																							break 'b98;
																						}
																					} else {
																						v358 = v355;
																						break 'b98;
																					}
																				} else {
																					v358 = v355;
																					break 'b98;
																				}
																			}
																			'b106: {
																				v359 = bic_r(v315, v317);
																				v361 = ceq_r(v358, R([vdupq_n_u32(0); 2]));
																				v362 = and_r(v359, v361);
																				v363 = bic_r(v359, v362);
																				v364 = bic_r(v363, v317);
																				v365 = any(&v364);
																				if v365 {
																					if v323 {
																						(((v87 as u64)) as *mut u32).write_unaligned(4u32);
																						i37829b0b35cbe62d(cx, fp.wrapping_add(9216), v364, a0, v318);
																						v409 = orr_r(v317, v364);
																						v403 = v409;
																						break 'b106;
																					} else {
																						if v365 {
																							'b119: {
																								if v365 {
																									v434 = (((v92 as u64)) as *const u32).read_unaligned();
																									if ((0u32 < v434)) {
																										(v414, v415) = (splat64(2611923443488327891u64 as u64), 0u32);
																										'l122: loop {
																											v416 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(9216), v364, a0, v415);
																											v418 = icb712607ec6cc54d(cx, fp.wrapping_add(9216), v364, v60, 0u32, v414, ((v416 as u64)));
																											if v365 {
																												v440 = v415.wrapping_add(1u32);
																												if v365 {
																													v443 = (((v92 as u64)) as *const u32).read_unaligned();
																													if ((v440 < v443)) {
																														(v414, v415) = (v418, v440);
																														continue 'l122;
																													} else {
																														v420 = v418;
																														break 'b119;
																													}
																												} else {
																													v420 = v418;
																													break 'b119;
																												}
																											} else {
																												v420 = v418;
																												break 'b119;
																											}
																										}
																									} else {
																										v420 = splat64(2611923443488327891u64 as u64);
																										break 'b119;
																									}
																								} else {
																									v420 = splat64(2611923443488327891u64 as u64);
																									break 'b119;
																								}
																							}
																							v421 = i1db2e76031f47c24(cx, fp.wrapping_add(9216), v364, v60, 0u32, v316, v420);
																							(((v87 as u64)) as *mut u32).write_unaligned(1u32);
																							(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v316);
																							(((v83 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v421, (32u64 as u32) % 64))))[last(&v364)] as u32));
																							v428 = (((v83 as u64)) as *const u32).read_unaligned();
																							(((v85 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v428 as u32), (lo::<2, 4>(v421))))[last(&v364)] as u32));
																							v432 = orr_r(v317, v364);
																							v403 = v432;
																							break 'b106;
																						} else {
																							v403 = v317;
																							break 'b106;
																						}
																					}
																				} else {
																					v403 = v317;
																					break 'b106;
																				}
																			}
																			v404 = bic_r(v315, v403);
																			v405 = any(&v404);
																			if v405 {
																				v449 = v316.wrapping_add(1u32);
																				if v405 {
																					if ((v449 < v313)) {
																						(v315, v316, v317) = (v404, v449, v403);
																						continue 'l83;
																					} else {
																						v298 = v403;
																						break 'b73;
																					}
																				} else {
																					v298 = v403;
																					break 'b73;
																				}
																			} else {
																				v298 = v403;
																				break 'b73;
																			}
																		}
																	}
																} else {
																	v298 = v232;
																	break 'b73;
																}
															} else {
																v298 = v232;
																break 'b73;
															}
														} else {
															v298 = v232;
															break 'b73;
														}
													}
													v299 = bic_r(v249, v298);
													v300 = any(&v299);
													if v300 {
														v457 = v231.wrapping_add(1u32);
														(v230, v231, v232) = (v299, v457, v298);
														continue 'l38;
													} else {
														v235 = v298;
														break 'b46;
													}
												} else {
													v235 = v232;
													break 'b46;
												}
											} else {
												v235 = v232;
												break 'b46;
											}
										}
										v236 = bic_r(v176, v235);
										v237 = any(&v236);
										if v237 {
											v461 = ceq_r(v193, splat(0u32 as u32));
											v462 = and_r(v236, v461);
											v463 = orr_r(v235, v462);
											v464 = bic_r(v236, v463);
											v465 = any(&v464);
											if v465 {
												(v470, v471, v472) = (v464, splat(v68 as u32), splat(v70 as u32));
												'l56: loop {
													'b68: {
														v473 = any(&v470);
														if v473 {
															v481 = clt_r(v471, v472);
															v482 = and_r(v470, v481);
															v483 = any(&v482);
															if v483 {
																v488 = add_r(v471, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v472, v471).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																v489 = i64dbaadb5da408bb(cx, fp.wrapping_add(9216), v482, a0, v52, v488, v193);
																v491 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v489.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																v492 = and_r(v482, v491);
																v493 = bic_r(v482, v491);
																v495 = bsl_r(v492, add_r(v488, splat(1u32 as u32)), v471);
																v496 = bsl_r(v493, v488, v472);
																v497 = bic_r(v482, v463);
																(v470, v471, v472) = (v497, v495, v496);
																continue 'l56;
															} else {
																break 'b68;
															}
														} else {
															break 'b68;
														}
													}
													(((v87 as u64)) as *mut u32).write_unaligned(0u32);
													(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v193)[last(&v464)] as u32));
													(((v83 as u64)) as *mut u32).write_unaligned((words2(v471)[last(&v464)] as u32));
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

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia9919a35e6ba342b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(58880);
				i1823c025cb38e480(cx, fp.wrapping_add(38912), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(41984);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(38912), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v98, v48, v115);
				v117 = fla((fp as u64).wrapping_add(33792), 64);
				id65f7a39b1ceebfa(cx, fp.wrapping_add(38912), v98, v101, v117, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia9a44d6e349543dd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wv_proposed`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia9a484131a1e3e83(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u64, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: u32;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v116: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v133: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v134: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v200: R<2>;
	'b5: {
		v2 = k;
		v21 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = add_r(a3, splat(4u32 as u32));
		v32 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = i99181a855574700e(cx, fp.wrapping_add(66560), v2, v24, v32);
		v34 = add_r(a3, splat(12u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v34), 1);
		v39 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v37.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v40 = add_r(a2, splat(24u32 as u32));
		v42 = add64(splat64(v26 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
		v43 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v40), 1);
		v44 = fla((fp as u64).wrapping_add(66560), 296);
		cpy(at((fp as u64).wrapping_add(66560), iota(0), 296), [(a0 as u64); 8], &v2, 296);
		v46 = fla((fp as u64).wrapping_add(66816), 296);
		stj_u32(v2, v43, |j| (((fp as u64).wrapping_add(66816)).wrapping_add(j as u64 * 296)) as *mut u8);
		v48 = fla((fp as u64).wrapping_add(66820), 296);
		stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66820)).wrapping_add(j as u64 * 296)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(66824), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66824)).wrapping_add(j as u64 * 296)) as *mut u8);
		v52 = fla((fp as u64).wrapping_add(66828), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66828)).wrapping_add(j as u64 * 296)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(66832), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66832)).wrapping_add(j as u64 * 296)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(66836), 296);
		stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66836)).wrapping_add(j as u64 * 296)) as *mut u8);
		v58 = fla((fp as u64).wrapping_add(11520), 296);
		cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(66560), &v2, 296);
		v61 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v61 as u32), a1), splat(2u32 as u32))));
		v68 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v2, v65), 1);
		v70 = iad6eb7ed1515659a(cx, fp.wrapping_add(66560), v2, v58, a1, v33, v39, v68);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v2, v72);
		v74 = bic_r(v2, v73);
		v75 = any(&v74);
		if v75 {
			v77 = ceq_r(v39, splat(4u32 as u32));
			v81 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32))));
			v84 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v74, v81), 1);
			v85 = ceq_r(v84, splat(4294967295u32 as u32));
			v87 = and_r(v77, v85);
			v88 = and_r(v74, v87);
			v89 = orr_r(v73, v88);
			v90 = bic_r(v74, v89);
			v91 = any(&v90);
			if v91 {
				'b10: {
					v96 = v77;
					v97 = and_r(v90, v96);
					v98 = bic_r(v90, v96);
					v99 = any(&v97);
					if v99 {
						v102 = v85;
						v103 = bic_r(v97, v102);
						v104 = any(&v103);
						if v104 {
							v118 = fla((fp as u64).wrapping_add(72448), 80);
							v119 = (fp as u64).wrapping_add(72448);
							v120 = (fp as u64).wrapping_add(84480);
							ib96f4408062a99c9(cx, fp.wrapping_add(75776), v103, a0, v84, v119.wrapping_sub(v120));
							v124 = ld_u32(((fp as u64).wrapping_add(72448).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v125 = bsl_r(v103, v124, splat(0u32 as u32));
							v107 = v125;
							break 'b10;
						} else {
							v107 = splat(0u32 as u32);
							break 'b10;
						}
					} else {
						v107 = splat(v21 as u32);
						break 'b10;
					}
				}
				v108 = bsl_r(v98, splat(0u32 as u32), v107);
				v109 = fla((fp as u64).wrapping_add(31488), 384);
				v110 = fla((fp as u64).wrapping_add(43776), 384);
				v111 = (fp as u64).wrapping_add(43776);
				v112 = (fp as u64).wrapping_add(102912);
				i2eae2d5da9a63e4e(cx, fp.wrapping_add(66560), v90, v58, a1, a3, v33, v70, v111.wrapping_sub(v112));
				cpyb((fp as u64).wrapping_add(31488), (fp as u64).wrapping_add(43776), &v90, 384);
				v116 = i94256fa14f289fee(cx, fp.wrapping_add(66560), v90, v109);
				(v128, v129, v130) = (v90, v116, splat(0u32 as u32));
				'l11: loop {
					'b16: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b21: {
									v142 = and_r(v138, v96);
									v143 = any(&v142);
									if v143 {
										'b22: {
											v146 = cge_r(v129, v108);
											v147 = v146;
											v148 = bic_r(v142, v147);
											v149 = any(&v148);
											if v149 {
												v159 = i699ad5f3b49d2364(cx, fp.wrapping_add(66560), v148, a0, v84, v129);
												v161 = bsl_r(v148, ceq_r(v159, R([vdupq_n_u32(0); 2])), v146);
												v164 = v161;
												break 'b22;
											} else {
												v164 = v146;
												break 'b22;
											}
										}
										v165 = bsl_r(v142, v164, v77);
										v152 = v165;
										break 'b21;
									} else {
										v152 = v77;
										break 'b21;
									}
								}
								'b27: {
									v153 = v152;
									v154 = and_r(v138, v153);
									v155 = bic_r(v138, v154);
									v156 = bic_r(v155, v89);
									v157 = any(&v156);
									if v157 {
										cpyb((fp as u64).wrapping_add(66560), (fp as u64).wrapping_add(11520), &v156, 296);
										v168 = iee37d70c7c04871f(cx, fp.wrapping_add(77824), v156, v44, a1, a3, v33, v70, v129, splat(4294967295u32 as u32));
										v170 = ceq_r(v168, R([vdupq_n_u32(0); 2]));
										v171 = and_r(v156, v170);
										v172 = orr_r(v154, v171);
										v173 = bic_r(v156, v172);
										v174 = bic_r(v173, v89);
										v175 = any(&v174);
										if v175 {
											v182 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v174, v40), 1);
											cpy(at((fp as u64).wrapping_add(66560), iota(0), 296), [(a0 as u64); 8], &v174, 296);
											stj_u32(v174, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66816)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, a3, |j| (((fp as u64).wrapping_add(66820)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v33, |j| (((fp as u64).wrapping_add(66824)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v70, |j| (((fp as u64).wrapping_add(66828)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v129, |j| (((fp as u64).wrapping_add(66832)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v182, |j| (((fp as u64).wrapping_add(66836)).wrapping_add(j as u64 * 296)) as *mut u8);
											v190 = fla((fp as u64).wrapping_add(77824), 4);
											v192 = fla((fp as u64).wrapping_add(56320), 296);
											cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(66560), &v174, 296);
											v195 = ie03f0677a6b34533(cx, fp.wrapping_add(66560), v174, v192, a1, a2, false, splat64(a4 as u64), add_r(a5, v130));
											v197 = bsl_r(v174, add_r(v130, v195), v130);
											v178 = v197;
											break 'b27;
										} else {
											v178 = v130;
											break 'b27;
										}
									} else {
										v178 = v130;
										break 'b27;
									}
								}
								v179 = bic_r(v138, v89);
								v180 = any(&v179);
								if v180 {
									v200 = i94256fa14f289fee(cx, fp.wrapping_add(66560), v179, v109);
									(v128, v129, v130) = (v179, v200, v178);
									continue 'l11;
								} else {
									v133 = v178;
									break 'b16;
								}
							} else {
								v133 = v130;
								break 'b16;
							}
						} else {
							v133 = v130;
							break 'b16;
						}
					}
					v134 = bsl_r(v90, v133, splat(0u32 as u32));
					v94 = v134;
					break 'b5;
				}
			} else {
				v94 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v94 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v94;
}

/// `k0_relation`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia9c0b9a0ed58d4de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i61a87dcbded86f79(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i078397e47a53f448(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `chg_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia9cdcd7d7eaffcb5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v38: bool;
	let mut v62: bool;
	let mut v42: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v60: bool;
	let mut v65: bool;
	'b3: {
		v2 = k;
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = 2560u32.wrapping_add(24u32.wrapping_mul(a1));
		v28 = (((v16.wrapping_add(((v24.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (v28 == 0u32);
		if v29 {
			v34 = (((v16.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (v34 > 0u32);
			v38 = v35;
			break 'b3;
		} else {
			v38 = v29;
			break 'b3;
		}
	}
	'b6: {
		if ((!v38)) {
			v62 = false;
			break 'b6;
		} else {
			v42 = 2u32.wrapping_mul(v18);
			v50 = (((v16.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(v42.wrapping_add(v20.wrapping_mul(0u32)).wrapping_add(a1))) as u64))) as u64)) as *const u32).read_unaligned();
			v58 = (((v16.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(v42.wrapping_add(v20.wrapping_mul(6u32)).wrapping_add(v50))) as u64))) as u64)) as *const u32).read_unaligned();
			v60 = (((v58 & 8u32)) == 0u32);
			if v60 {
				v65 = (((v58 & 16u32)) != 0u32);
				v62 = v65;
				break 'b6;
			} else {
				v62 = v60;
				break 'b6;
			}
		}
	}
	return v62;
}

/// `ix_rank`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia9fa561f0c5b0787(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = ia7b81a2a0997194b(cx, fp.wrapping_add(11264), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaa199237a771ae20(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = idca6d7abdf0fca60(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `po_free`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaa226c15d3ed6815(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i65f6d1b0a6a63f4c(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = iece8f6b2681c14f8(cx, fp.wrapping_add(12800), v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `stats_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaa5b8311c17f8a19(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v62: u32;
	let mut v72: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v77: bool;
	let mut v79: u32;
	let mut v58: u64;
	let mut v59: u64;
	v4 = k;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v23 = (fp as u64).wrapping_add(7168);
	v24 = v23.wrapping_add(40u64);
	v25 = (fp as u64).wrapping_add(16640);
	v26 = (fp as u64).wrapping_add(51712);
	i63423ad3e19799cd(cx, fp.wrapping_add(34304), v4, a0, a1, v25.wrapping_sub(v26));
	core::ptr::copy((v25 as u64) as *const u8, (v24 as u64) as *mut u8, 248);
	v31 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v23 as u64)) as *mut u32).write_unaligned(((v31 as u32)));
	v34 = (fp as u64).wrapping_add(7172);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v34 as u64)) as *mut u32).write_unaligned(((v36 as u32)));
	v39 = (fp as u64).wrapping_add(7176);
	v41 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v39 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
	v44 = (fp as u64).wrapping_add(7180);
	(((v44 as u64)) as *mut u32).write_unaligned(v22);
	v46 = (fp as u64).wrapping_add(7184);
	(((v46 as u64)) as *mut u32).write_unaligned(6u32);
	v48 = (fp as u64).wrapping_add(7188);
	(((v48 as u64)) as *mut u32).write_unaligned(2u32);
	v51 = 0u32;
	'l1: loop {
		'b4: {
			v52 = v23.wrapping_add(24u64);
			v54 = ((v51 as u64)).wrapping_mul(4u64);
			v55 = v52.wrapping_add(v54);
			if ((v51 == 0u32)) {
				v62 = icf7bab90fdd56b21(cx, fp.wrapping_add(34304), v4, v24);
				v72 = v62;
				break 'b4;
			} else {
				v65 = (((v23.wrapping_add(v54) as u64)) as *const u32).read_unaligned();
				v70 = (((a1.wrapping_add(((v65.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v72 = v70;
				break 'b4;
			}
		}
		'b9: {
			(((v55 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v77 = any(&v4);
			if v77 {
				v79 = v51.wrapping_add(1u32);
				if v77 {
					if ((v79 < 3u32)) {
						v51 = v79;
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
		v58 = (fp as u64).wrapping_add(25088);
		v59 = a2.wrapping_add(v58);
		core::ptr::copy((v23 as u64) as *const u8, (v59 as u64) as *mut u8, 288);
		return ;
	}
}

/// `wave_head_room_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaacd6585c23da5ee(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v15: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v125: bool;
	let mut v123: bool;
	let mut v130: bool;
	let mut v128: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v225: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v279: u32;
	let mut v280: u64;
	let mut v281: R<4>;
	let mut v282: u32;
	let mut v283: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v286: bool;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v256: R<4>;
	let mut v260: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v263: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v266: u32;
	let mut v313: u32;
	let mut v314: u64;
	v15 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(46080);
	i9c8e94a77e689ade(cx, fp.wrapping_add(29184), v15, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v15) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = ia215259217eebe44(cx, fp.wrapping_add(29184), v15, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i6506bd37c82c5674(cx, fp.wrapping_add(29184), v15, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v15, v112);
			v114 = bic_r(v15, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v118 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v119 = (v118 == 2u32);
					if v119 {
						v125 = v119;
						break 'b12;
					} else {
						v123 = (v118 == 5u32);
						v125 = v123;
						break 'b12;
					}
				}
				'b15: {
					if v125 {
						v130 = v125;
						break 'b15;
					} else {
						v128 = (v118 == 6u32);
						v130 = v128;
						break 'b15;
					}
				}
				if ((!v130)) {
					return ;
				} else {
					if v115 {
						'b24: {
							v136 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v137 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v136);
							v139 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v140 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v139);
							v142 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v143 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v142);
							v145 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
							v146 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v145);
							v148 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v149 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v148);
							v151 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v152 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v151);
							v153 = (((v82 as u64)) as *const u32).read_unaligned();
							v155 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v157 = (((v79.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							v158 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v157);
							v160 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
							v161 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v160);
							v163 = (((v79.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v164 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v114, v64, v163);
							v165 = (fp as u64).wrapping_add(23296);
							v166 = (fp as u64).wrapping_add(32768);
							i1c573199502ecbeb(cx, fp.wrapping_add(29184), v114, v79, v158, v161, 5u32, v155, 2u32, v164, v165.wrapping_sub(v166));
							v169 = fla((fp as u64).wrapping_add(23296), 56);
							v170 = (l64(v169)[first(&v114) & 7] as u64);
							core::ptr::copy((v170 as u64) as *const u8, (v165 as u64) as *mut u8, 56);
							if v115 {
								v195 = v149.wrapping_add(320u64);
								v196 = (((v195 as u64)) as *const u32).read_unaligned();
								if ((0u32 < v196)) {
									(v174, v175, v176, v177, v178, v179) = (0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									'l25: loop {
										'b34: {
											v180 = fla((fp as u64).wrapping_add(27392), 24);
											v181 = i8b4343035ea04f63(cx, fp.wrapping_add(29184), v114, splat64(v64 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v165 as u64), splat64(v149 as u64), splat64(v152 as u64), splat(v174 as u32), v153, v155, v180);
											v183 = ceq_r(v181, splat(4294967295u32 as u32));
											v184 = and_r(v114, v183);
											v185 = bic_r(v114, v184);
											v186 = bic_r(v185, v113);
											v187 = any(&v186);
											if v187 {
												v202 = bsl_r(v186, splat(if true { u32::MAX } else { 0 }), v175);
												v203 = fla((fp as u64).wrapping_add(27396), 24);
												v204 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v206 = cgt_r(v204, v176);
												v207 = and_r(v186, v206);
												v208 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v209 = bsl_r(v207, v208, v176);
												v210 = i739db7f31ec694ef(cx, fp.wrapping_add(29184), v186, v152, v181);
												v211 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v214 = add_r(v210, mul_r(splat(8u32 as u32), add_r(v211, splat(0u32 as u32))));
												v217 = ld_u64((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v186, v214), 1);
												v218 = i739db7f31ec694ef(cx, fp.wrapping_add(29184), v186, v152, v181);
												v219 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
												v222 = add_r(v218, mul_r(splat(8u32 as u32), add_r(v219, splat(5u32 as u32))));
												v225 = ld_u64((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v186, v222), 1);
												v228 = bsl_r(v186, add_r(v177, (lo::<2, 4>(v225))), v177);
												v230 = eq64(and_r(v217, splat64((1i64 as i64) as u64)), splat64((0i64 as i64) as u64));
												v233 = orr_r(v230, splat(if ((v118 == 5u32)) { u32::MAX } else { 0 }));
												v234 = and_r(v186, v233);
												v235 = any(&v234);
												if v235 {
													v244 = v230;
													v245 = bic_r(v234, v244);
													v248 = bsl_r(v234, add_r(v178, bsl_r(v245, splat(0u32 as u32), splat(1u32 as u32))), v178);
													v249 = i739db7f31ec694ef(cx, fp.wrapping_add(29184), v234, v152, v181);
													v250 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
													v253 = add_r(v249, mul_r(splat(8u32 as u32), add_r(v250, splat(2u32 as u32))));
													v256 = ld_u64((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v234, v253), 1);
													v260 = bsl_r(v234, add_r(v179, mul_r(splat(16u32 as u32), (lo::<2, 4>(v256)))), v179);
													(v238, v239, v240, v241, v242) = (v202, v209, v228, v248, v260);
													break 'b34;
												} else {
													(v238, v239, v240, v241, v242) = (v202, v209, v228, v178, v179);
													break 'b34;
												}
											} else {
												(v238, v239, v240, v241, v242) = (v175, v176, v177, v178, v179);
												break 'b34;
											}
										}
										if v115 {
											v263 = v174.wrapping_add(1u32);
											if v115 {
												v266 = (((v195 as u64)) as *const u32).read_unaligned();
												if ((v263 < v266)) {
													(v174, v175, v176, v177, v178, v179) = (v263, v238, v239, v240, v241, v242);
													continue 'l25;
												} else {
													(v189, v190, v191, v192, v193) = (v238, v239, v241, v240, v242);
													break 'b24;
												}
											} else {
												(v189, v190, v191, v192, v193) = (v238, v239, v241, v240, v242);
												break 'b24;
											}
										} else {
											(v189, v190, v191, v192, v193) = (v238, v239, v241, v240, v242);
											break 'b24;
										}
									}
								} else {
									(v189, v190, v191, v192, v193) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									break 'b24;
								}
							} else {
								(v189, v190, v191, v192, v193) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b24;
							}
						}
						if v115 {
							'b35: {
								v272 = ceq_r(v189, R([vdupq_n_u32(0); 2]));
								v273 = v272;
								v274 = bic_r(v114, v273);
								v275 = any(&v274);
								if v275 {
									v279 = (((v79.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
									v280 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v274, v64, v279);
									v281 = fla((fp as u64).wrapping_add(27136), 16);
									v282 = (words2(v190)[first(&v274) & 7] as u32);
									v283 = (words2(v191)[first(&v274) & 7] as u32);
									v284 = (words2(v192)[first(&v274) & 7] as u32);
									v285 = (words2(v193)[first(&v274) & 7] as u32);
									v286 = i90aa49780f4bfc49(cx, fp.wrapping_add(29184), v274, v280, v282, v283, v284, v285, v281);
									v288 = bsl_r(v274, splat(if ((!v286)) { u32::MAX } else { 0 }), v272);
									v291 = v288;
									break 'b35;
								} else {
									v291 = v272;
									break 'b35;
								}
							}
							v292 = v291;
							v293 = and_r(v114, v292);
							v294 = orr_r(v113, v293);
							v295 = bic_r(v114, v294);
							v296 = any(&v295);
							if v296 {
								v298 = v79.wrapping_add(68u64);
								v299 = (((v298 as u64)) as *const u32).read_unaligned();
								v300 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v295, v64, v299);
								v301 = fla((fp as u64).wrapping_add(27136), 16);
								v302 = i605753a151184494(cx, fp.wrapping_add(29184), v295, v300, v301);
								v304 = i4226138c877007b4(cx, fp.wrapping_add(29184), v295, v90, 17u32, cat_w(v302, R([vdupq_n_u32(0); 2])));
								v306 = ceq_r(v304, R([vdupq_n_u32(0); 2]));
								v307 = and_r(v295, v306);
								v308 = orr_r(v294, v307);
								v309 = bic_r(v295, v308);
								v310 = any(&v309);
								if v310 {
									v313 = (((v298 as u64)) as *const u32).read_unaligned();
									v314 = if4d177b29973b08b(cx, fp.wrapping_add(29184), v309, v64, v313);
									i8ba5834aa74e75c1(cx, fp.wrapping_add(29184), v309, v314, v301);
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
			} else {
				return ;
			}
		}
	}
}

/// `ch_pv_binds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaae5b86f3b74efc6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v97: u32;
	'b5: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v2) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = cne_r(a3, splat(4294967294u32 as u32));
				v32 = v31;
				v33 = and_r(v2, v32);
				v34 = any(&v33);
				if v34 {
					v40 = i11b411027c17c0e0(cx, fp.wrapping_add(10752), v33, a0, a1, a2, a3);
					v42 = bsl_r(v33, ceq_r(v40, splat(4294967295u32 as u32)), v31);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v31;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v2, v46);
				v48 = any(&v47);
				if v48 {
					v50 = lda_u64(a2, v47);
					v52 = lda_u64(add64(a2, splat64(8u64 as u64)), v47);
					v53 = i300c74435a79c5f1(cx, fp.wrapping_add(10752), v47, a0, a1, v50, v52, a3, a4);
					(v56, v57) = (v47, v53);
					break 'b9;
				} else {
					(v56, v57) = (v8, splat(if v12 { u32::MAX } else { 0 }));
					break 'b9;
				}
			}
			v58 = bic_r(v2, v56);
			v59 = any(&v58);
			if v59 {
				v61 = i7d155ecadc05667b(cx, fp.wrapping_add(10752), v58, a0, a1, a2, a3);
				(v64, v65, v66, v67) = (v58, 0u32, v57, v56);
				'l12: loop {
					'b17: {
						v68 = any(&v64);
						if v68 {
							v76 = clt_r(splat(v65 as u32), v61);
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = fla((fp as u64).wrapping_add(9984), 8);
								v82 = ieb70d624c056203c(cx, fp.wrapping_add(10752), v77, a0, a1, a2, a3, splat(v65 as u32), v81);
								v83 = ceq_r(v82, splat(1u32 as u32));
								v84 = v83;
								v85 = and_r(v77, v84);
								v86 = ld64n((fp as u64).wrapping_add(9984) as u64);
								v89 = and_r(v83, eq64(v86, a4));
								v90 = and_r(v77, v89);
								v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), v66);
								v92 = orr_r(v67, v90);
								v93 = bic_r(v77, v92);
								v94 = any(&v93);
								if v94 {
									v97 = v65.wrapping_add(1u32);
									(v64, v65, v66, v67) = (v93, v97, v91, v92);
									continue 'l12;
								} else {
									(v70, v71) = (v92, v91);
									break 'b17;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b17;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b17;
						}
					}
					v72 = bic_r(v58, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v57;
				break 'b5;
			}
		} else {
			v36 = idc3db7b7f64087ac(cx, fp.wrapping_add(0), v2, v15, v19, v24, a3, a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

