//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe fn i7044de532cdd1abe(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		{ let i = words2(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words2(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
		{ let i = words2(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words2(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				{ let i = words2(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `ch_item_reads`, called.
pub(super) unsafe fn i711a7a4c11c82d19(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v56: u32;
	let mut v61: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39) = (v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v43 == a3)) {
							v56 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v56 & 255u32)) == 255u32)) {
								v61 = orr_r(v38, v3);
								(v73, v74, v75) = (v61, v36, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v67 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v71 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
					(v73, v74, v75) = (v38, v71, v37);
					break 'b10;
				}
				v76 = bic_r(v3, v73);
				v77 = any(&v76);
				if v77 {
					v79 = v39.wrapping_add(1u32);
					if v77 {
						if ((v79 < v33)) {
							(v36, v37, v38, v39) = (v74, v75, v73, v79);
							continue 'l3;
						} else {
							(v46, v47) = (v73, v75);
							break 'b4;
						}
					} else {
						(v46, v47) = (v73, v75);
						break 'b4;
					}
				} else {
					(v46, v47) = (v73, v75);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v14, v18);
			break 'b4;
		}
	}
	v48 = bic_r(v3, v46);
	return (if any(&v48) { false } else { v47 });
}

/// `clif_tape_end`, called.
pub(super) unsafe fn i7122dcc3e05b9226(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ifc7a4e071abad49d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i0e429897ae7617bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `clif_f16_start`, called.
#[inline]
pub(super) unsafe fn i71488c286de1c216(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i350adeef7b14cd37(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `blob_find`, called.
pub(super) unsafe fn i714e68a4f75e2f0d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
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
	i36c3099f859c06ff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i34612c627384fd1c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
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
									v79 = i3dc0e59efbc56c1d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									i4d7fc2074631b06c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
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
								v99 = i3dc0e59efbc56c1d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								i4d7fc2074631b06c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								sta_u32(a3, v65, (lo::<2, 4>(v105)));
								v108 = add64(a3, splat64(4u64 as u64));
								v109 = i3dc0e59efbc56c1d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								i4d7fc2074631b06c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								sta_u32(v108, v65, (lo::<2, 4>(v113)));
								v116 = add64(a3, splat64(8u64 as u64));
								v117 = i3dc0e59efbc56c1d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, a1, v30);
								i4d7fc2074631b06c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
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
							v136 = i34612c627384fd1c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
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

/// `probe_cmp`, called.
pub(super) unsafe fn i717d00d65118a691(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v37: R<4>;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v27: R<2>;
	let mut v61: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = 0i32;
	(v17, v18, v19, v20, v21, v22) = (v1, 0u32, splat(v7 as u32), splat(v14 as u32), splat(v14 as u32), v8);
	'l1: loop {
		'b6: {
			v23 = any(&v17);
			if v23 {
				v31 = clt_r(splat(v18 as u32), a3);
				v32 = and_r(v17, v31);
				v33 = any(&v32);
				if v33 {
					v37 = lda_u64(add64(a0, splat64(280u64 as u64)), v32);
					v39 = (4u32.wrapping_mul(v18) as u64);
					v43 = bsl_r(v32, and_r((lo::<2, 4>(shr64(v37, (v39 as u32) % 64))), splat(15u32 as u32)), v19);
					v44 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a1, a2, v43);
					v45 = iad59f21990aabc36(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a0, v18);
					v47 = ne64(v44, v45);
					v48 = and_r(v32, v47);
					v50 = lt64s(v44, v45);
					v51 = and_r(v48, v50);
					v52 = bic_r(v48, v50);
					v54 = bsl_r(v52, splat((1i64 as i32) as u32), bsl_r(v51, splat((-1i64 as i32) as u32), v20));
					v55 = bsl_r(v48, v54, v21);
					v56 = orr_r(v22, v48);
					v57 = bic_r(v32, v56);
					v58 = any(&v57);
					if v58 {
						v61 = v18.wrapping_add(1u32);
						(v17, v18, v19, v20, v21, v22) = (v57, v61, v43, v54, v55, v56);
						continue 'l1;
					} else {
						(v25, v26) = (v56, v55);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `ukl_sg_shuffle_up_u64`, called.
pub(super) unsafe fn i71e5eec69972b502(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `merge_sketch_items_n`, called.
pub(super) unsafe fn i72319e4704ed2965(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		i4edcf8b3456d221c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v17 = (((v11.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64).wrapping_add(20736);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v21, v17);
		v24 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (cx.fp as u64).wrapping_add(25600);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 208);
			v39 = (cx.fp as u64).wrapping_add(25784);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `packed_perm`, called.
pub(super) unsafe fn i723edf3c74333c29(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v11 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v11 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `delta_work`, called.
pub(super) unsafe fn i72434da58628db53(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v24: R<2>;
	let mut v27: u64;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v96: R<4>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<4>;
	let mut v109: R<4>;
	let mut v114: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v130: R<4>;
	let mut v142: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<4>;
	let mut v154: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v170: R<4>;
	let mut v182: bool;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v194: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v221: R<4>;
	let mut v210: R<4>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<4>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<4>;
	let mut v234: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v250: R<4>;
	let mut v262: bool;
	let mut v264: R<4>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: R<4>;
	let mut v276: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<4>;
	let mut v274: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v290: R<4>;
	let mut v302: bool;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v329: R<4>;
	let mut v314: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v341: R<4>;
	let mut v330: R<4>;
	let mut v342: bool;
	let mut v344: R<4>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<4>;
	let mut v354: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v370: R<4>;
	let mut v382: bool;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v409: R<4>;
	let mut v394: R<4>;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v421: R<4>;
	let mut v410: R<4>;
	let mut v422: bool;
	let mut v424: R<4>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v433: R<4>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v449: R<4>;
	let mut v434: R<4>;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v458: R<4>;
	let mut v461: R<4>;
	let mut v450: R<4>;
	let mut v462: bool;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v489: R<4>;
	let mut v474: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v496: R<2>;
	let mut v498: R<4>;
	let mut v501: R<4>;
	let mut v490: R<4>;
	let mut v502: bool;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v513: R<4>;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v519: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v529: R<4>;
	let mut v514: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v536: R<2>;
	let mut v538: R<4>;
	let mut v541: R<4>;
	let mut v530: R<4>;
	let mut v542: bool;
	let mut v544: R<4>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v553: R<4>;
	let mut v556: R<4>;
	let mut v558: R<2>;
	let mut v559: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v569: R<4>;
	let mut v554: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v570: R<4>;
	let mut v582: bool;
	let mut v584: R<4>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v593: R<4>;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v599: R<4>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v609: R<4>;
	let mut v594: R<4>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v616: R<2>;
	let mut v618: R<4>;
	let mut v621: R<4>;
	let mut v610: R<4>;
	let mut v622: bool;
	let mut v624: R<4>;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v633: R<4>;
	let mut v636: R<4>;
	let mut v638: R<2>;
	let mut v639: R<4>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v649: R<4>;
	let mut v634: R<4>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v656: R<2>;
	let mut v658: R<4>;
	let mut v661: R<4>;
	let mut v650: R<4>;
	let mut v662: bool;
	let mut v664: R<4>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v673: R<4>;
	let mut v676: R<4>;
	let mut v678: R<2>;
	let mut v679: R<4>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v689: R<4>;
	let mut v674: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v696: R<2>;
	let mut v698: R<4>;
	let mut v701: R<4>;
	let mut v690: R<4>;
	let mut v702: bool;
	let mut v704: R<4>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v713: R<4>;
	let mut v716: R<4>;
	let mut v718: R<2>;
	let mut v719: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: bool;
	let mut v729: R<4>;
	let mut v714: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v736: R<2>;
	let mut v738: R<4>;
	let mut v741: R<4>;
	let mut v730: R<4>;
	let mut v742: bool;
	let mut v744: R<4>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v753: R<4>;
	let mut v756: R<4>;
	let mut v758: R<2>;
	let mut v759: R<4>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v769: R<4>;
	let mut v754: R<4>;
	let mut v773: R<4>;
	let mut v774: R<4>;
	let mut v776: R<2>;
	let mut v778: R<4>;
	let mut v781: R<4>;
	let mut v770: R<4>;
	let mut v782: bool;
	let mut v784: R<4>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v793: R<4>;
	let mut v796: R<4>;
	let mut v798: R<2>;
	let mut v799: R<4>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v809: R<4>;
	let mut v794: R<4>;
	let mut v813: R<4>;
	let mut v814: R<4>;
	let mut v816: R<2>;
	let mut v818: R<4>;
	let mut v821: R<4>;
	let mut v810: R<4>;
	let mut v822: bool;
	let mut v824: R<4>;
	let mut v826: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v833: R<4>;
	let mut v836: R<4>;
	let mut v838: R<2>;
	let mut v839: R<4>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: bool;
	let mut v849: R<4>;
	let mut v834: R<4>;
	let mut v853: R<4>;
	let mut v854: R<4>;
	let mut v856: R<2>;
	let mut v858: R<4>;
	let mut v861: R<4>;
	let mut v850: R<4>;
	let mut v862: bool;
	let mut v864: R<4>;
	let mut v867: R<4>;
	let mut v868: R<4>;
	'b5: {
		v24 = k;
		v27 = 0u64;
		v51 = lda_u64(a0, v24);
		v52 = lda_u64(v51, v24);
		v53 = lda_u64(a0, v24);
		v54 = add64(v53, splat64(8u64 as u64));
		v58 = add64(v54, mul64(sub64(v52, splat64(1u64 as u64)), splat64(32u64 as u64)));
		v59 = eq64(v52, splat64(0u64 as u64));
		v60 = v59;
		v61 = bic_r(v24, v60);
		v62 = lda_u32(v58, v61);
		v65 = orr_r(v59, cne_r(v62, splat(4294967295u32 as u32)));
		v66 = and_r(v24, v65);
		v67 = bic_r(v24, v66);
		v68 = any(&v67);
		if v68 {
			'b6: {
				v70 = add64(a0, splat64(168u64 as u64));
				v71 = lda_u64(v70, v67);
				v73 = lda_u32(add64(v71, splat64(0u64 as u64)), v67);
				v74 = add64(v58, splat64(16u64 as u64));
				v75 = lda_u64(v74, v67);
				v79 = ceq_r(v73, (lo::<2, 4>(shr64(v75, (32u64 as u32) % 64))));
				v80 = and_r(v67, v79);
				v81 = bic_r(v67, v79);
				v82 = any(&v80);
				if v82 {
					v88 = lda_u64(add64(a0, splat64(8u64 as u64)), v80);
					v89 = lda_u64(v70, v80);
					v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v80);
					v93 = sub64(v88, cat_w(v91, R([vdupq_n_u32(0); 2])));
					v96 = v93;
					break 'b6;
				} else {
					v96 = splat64(v27 as u64);
					break 'b6;
				}
			}
			'b11: {
				v97 = any(&v81);
				if v97 {
					'b14: {
						v99 = lda_u64(v70, v81);
						v101 = lda_u32(add64(v99, splat64(0u64 as u64)), v81);
						v103 = ceq_r(v101, splat(0u32 as u32));
						v104 = bic_r(v81, v103);
						v105 = any(&v104);
						if v105 {
							'b15: {
								v116 = lda_u64(v70, v104);
								v118 = lda_u32(add64(v116, splat64(8u64 as u64)), v104);
								v119 = lda_u64(v74, v104);
								v123 = ceq_r(v118, (lo::<2, 4>(shr64(v119, (32u64 as u32) % 64))));
								v124 = and_r(v104, v123);
								v125 = bic_r(v104, v123);
								v126 = any(&v124);
								if v126 {
									v133 = lda_u64(add64(a0, splat64(16u64 as u64)), v124);
									v134 = lda_u64(v70, v124);
									v136 = lda_u32(add64(v134, splat64(12u64 as u64)), v124);
									v138 = sub64(v133, cat_w(v136, R([vdupq_n_u32(0); 2])));
									v141 = v138;
									break 'b15;
								} else {
									v141 = splat64(v27 as u64);
									break 'b15;
								}
							}
							'b20: {
								v142 = any(&v125);
								if v142 {
									'b23: {
										v144 = lda_u64(v70, v125);
										v146 = lda_u32(add64(v144, splat64(8u64 as u64)), v125);
										v148 = ceq_r(v146, splat(0u32 as u32));
										v149 = bic_r(v125, v148);
										v150 = any(&v149);
										if v150 {
											'b24: {
												v156 = lda_u64(v70, v149);
												v158 = lda_u32(add64(v156, splat64(16u64 as u64)), v149);
												v159 = lda_u64(v74, v149);
												v163 = ceq_r(v158, (lo::<2, 4>(shr64(v159, (32u64 as u32) % 64))));
												v164 = and_r(v149, v163);
												v165 = bic_r(v149, v163);
												v166 = any(&v164);
												if v166 {
													v173 = lda_u64(add64(a0, splat64(24u64 as u64)), v164);
													v174 = lda_u64(v70, v164);
													v176 = lda_u32(add64(v174, splat64(20u64 as u64)), v164);
													v178 = sub64(v173, cat_w(v176, R([vdupq_n_u32(0); 2])));
													v181 = v178;
													break 'b24;
												} else {
													v181 = splat64(v27 as u64);
													break 'b24;
												}
											}
											'b29: {
												v182 = any(&v165);
												if v182 {
													'b32: {
														v184 = lda_u64(v70, v165);
														v186 = lda_u32(add64(v184, splat64(16u64 as u64)), v165);
														v188 = ceq_r(v186, splat(0u32 as u32));
														v189 = bic_r(v165, v188);
														v190 = any(&v189);
														if v190 {
															'b33: {
																v196 = lda_u64(v70, v189);
																v198 = lda_u32(add64(v196, splat64(24u64 as u64)), v189);
																v199 = lda_u64(v74, v189);
																v203 = ceq_r(v198, (lo::<2, 4>(shr64(v199, (32u64 as u32) % 64))));
																v204 = and_r(v189, v203);
																v205 = bic_r(v189, v203);
																v206 = any(&v204);
																if v206 {
																	v213 = lda_u64(add64(a0, splat64(32u64 as u64)), v204);
																	v214 = lda_u64(v70, v204);
																	v216 = lda_u32(add64(v214, splat64(28u64 as u64)), v204);
																	v218 = sub64(v213, cat_w(v216, R([vdupq_n_u32(0); 2])));
																	v221 = v218;
																	break 'b33;
																} else {
																	v221 = splat64(v27 as u64);
																	break 'b33;
																}
															}
															'b38: {
																v222 = any(&v205);
																if v222 {
																	'b41: {
																		v224 = lda_u64(v70, v205);
																		v226 = lda_u32(add64(v224, splat64(24u64 as u64)), v205);
																		v228 = ceq_r(v226, splat(0u32 as u32));
																		v229 = bic_r(v205, v228);
																		v230 = any(&v229);
																		if v230 {
																			'b42: {
																				v236 = lda_u64(v70, v229);
																				v238 = lda_u32(add64(v236, splat64(32u64 as u64)), v229);
																				v239 = lda_u64(v74, v229);
																				v243 = ceq_r(v238, (lo::<2, 4>(shr64(v239, (32u64 as u32) % 64))));
																				v244 = and_r(v229, v243);
																				v245 = bic_r(v229, v243);
																				v246 = any(&v244);
																				if v246 {
																					v253 = lda_u64(add64(a0, splat64(40u64 as u64)), v244);
																					v254 = lda_u64(v70, v244);
																					v256 = lda_u32(add64(v254, splat64(36u64 as u64)), v244);
																					v258 = sub64(v253, cat_w(v256, R([vdupq_n_u32(0); 2])));
																					v261 = v258;
																					break 'b42;
																				} else {
																					v261 = splat64(v27 as u64);
																					break 'b42;
																				}
																			}
																			'b47: {
																				v262 = any(&v245);
																				if v262 {
																					'b50: {
																						v264 = lda_u64(v70, v245);
																						v266 = lda_u32(add64(v264, splat64(32u64 as u64)), v245);
																						v268 = ceq_r(v266, splat(0u32 as u32));
																						v269 = bic_r(v245, v268);
																						v270 = any(&v269);
																						if v270 {
																							'b51: {
																								v276 = lda_u64(v70, v269);
																								v278 = lda_u32(add64(v276, splat64(40u64 as u64)), v269);
																								v279 = lda_u64(v74, v269);
																								v283 = ceq_r(v278, (lo::<2, 4>(shr64(v279, (32u64 as u32) % 64))));
																								v284 = and_r(v269, v283);
																								v285 = bic_r(v269, v283);
																								v286 = any(&v284);
																								if v286 {
																									v293 = lda_u64(add64(a0, splat64(48u64 as u64)), v284);
																									v294 = lda_u64(v70, v284);
																									v296 = lda_u32(add64(v294, splat64(44u64 as u64)), v284);
																									v298 = sub64(v293, cat_w(v296, R([vdupq_n_u32(0); 2])));
																									v301 = v298;
																									break 'b51;
																								} else {
																									v301 = splat64(v27 as u64);
																									break 'b51;
																								}
																							}
																							'b56: {
																								v302 = any(&v285);
																								if v302 {
																									'b59: {
																										v304 = lda_u64(v70, v285);
																										v306 = lda_u32(add64(v304, splat64(40u64 as u64)), v285);
																										v308 = ceq_r(v306, splat(0u32 as u32));
																										v309 = bic_r(v285, v308);
																										v310 = any(&v309);
																										if v310 {
																											'b60: {
																												v316 = lda_u64(v70, v309);
																												v318 = lda_u32(add64(v316, splat64(48u64 as u64)), v309);
																												v319 = lda_u64(v74, v309);
																												v323 = ceq_r(v318, (lo::<2, 4>(shr64(v319, (32u64 as u32) % 64))));
																												v324 = and_r(v309, v323);
																												v325 = bic_r(v309, v323);
																												v326 = any(&v324);
																												if v326 {
																													v333 = lda_u64(add64(a0, splat64(56u64 as u64)), v324);
																													v334 = lda_u64(v70, v324);
																													v336 = lda_u32(add64(v334, splat64(52u64 as u64)), v324);
																													v338 = sub64(v333, cat_w(v336, R([vdupq_n_u32(0); 2])));
																													v341 = v338;
																													break 'b60;
																												} else {
																													v341 = splat64(v27 as u64);
																													break 'b60;
																												}
																											}
																											'b65: {
																												v342 = any(&v325);
																												if v342 {
																													'b68: {
																														v344 = lda_u64(v70, v325);
																														v346 = lda_u32(add64(v344, splat64(48u64 as u64)), v325);
																														v348 = ceq_r(v346, splat(0u32 as u32));
																														v349 = bic_r(v325, v348);
																														v350 = any(&v349);
																														if v350 {
																															'b69: {
																																v356 = lda_u64(v70, v349);
																																v358 = lda_u32(add64(v356, splat64(56u64 as u64)), v349);
																																v359 = lda_u64(v74, v349);
																																v363 = ceq_r(v358, (lo::<2, 4>(shr64(v359, (32u64 as u32) % 64))));
																																v364 = and_r(v349, v363);
																																v365 = bic_r(v349, v363);
																																v366 = any(&v364);
																																if v366 {
																																	v373 = lda_u64(add64(a0, splat64(64u64 as u64)), v364);
																																	v374 = lda_u64(v70, v364);
																																	v376 = lda_u32(add64(v374, splat64(60u64 as u64)), v364);
																																	v378 = sub64(v373, cat_w(v376, R([vdupq_n_u32(0); 2])));
																																	v381 = v378;
																																	break 'b69;
																																} else {
																																	v381 = splat64(v27 as u64);
																																	break 'b69;
																																}
																															}
																															'b74: {
																																v382 = any(&v365);
																																if v382 {
																																	'b77: {
																																		v384 = lda_u64(v70, v365);
																																		v386 = lda_u32(add64(v384, splat64(56u64 as u64)), v365);
																																		v388 = ceq_r(v386, splat(0u32 as u32));
																																		v389 = bic_r(v365, v388);
																																		v390 = any(&v389);
																																		if v390 {
																																			'b78: {
																																				v396 = lda_u64(v70, v389);
																																				v398 = lda_u32(add64(v396, splat64(64u64 as u64)), v389);
																																				v399 = lda_u64(v74, v389);
																																				v403 = ceq_r(v398, (lo::<2, 4>(shr64(v399, (32u64 as u32) % 64))));
																																				v404 = and_r(v389, v403);
																																				v405 = bic_r(v389, v403);
																																				v406 = any(&v404);
																																				if v406 {
																																					v413 = lda_u64(add64(a0, splat64(72u64 as u64)), v404);
																																					v414 = lda_u64(v70, v404);
																																					v416 = lda_u32(add64(v414, splat64(68u64 as u64)), v404);
																																					v418 = sub64(v413, cat_w(v416, R([vdupq_n_u32(0); 2])));
																																					v421 = v418;
																																					break 'b78;
																																				} else {
																																					v421 = splat64(v27 as u64);
																																					break 'b78;
																																				}
																																			}
																																			'b83: {
																																				v422 = any(&v405);
																																				if v422 {
																																					'b86: {
																																						v424 = lda_u64(v70, v405);
																																						v426 = lda_u32(add64(v424, splat64(64u64 as u64)), v405);
																																						v428 = ceq_r(v426, splat(0u32 as u32));
																																						v429 = bic_r(v405, v428);
																																						v430 = any(&v429);
																																						if v430 {
																																							'b87: {
																																								v436 = lda_u64(v70, v429);
																																								v438 = lda_u32(add64(v436, splat64(72u64 as u64)), v429);
																																								v439 = lda_u64(v74, v429);
																																								v443 = ceq_r(v438, (lo::<2, 4>(shr64(v439, (32u64 as u32) % 64))));
																																								v444 = and_r(v429, v443);
																																								v445 = bic_r(v429, v443);
																																								v446 = any(&v444);
																																								if v446 {
																																									v453 = lda_u64(add64(a0, splat64(80u64 as u64)), v444);
																																									v454 = lda_u64(v70, v444);
																																									v456 = lda_u32(add64(v454, splat64(76u64 as u64)), v444);
																																									v458 = sub64(v453, cat_w(v456, R([vdupq_n_u32(0); 2])));
																																									v461 = v458;
																																									break 'b87;
																																								} else {
																																									v461 = splat64(v27 as u64);
																																									break 'b87;
																																								}
																																							}
																																							'b92: {
																																								v462 = any(&v445);
																																								if v462 {
																																									'b95: {
																																										v464 = lda_u64(v70, v445);
																																										v466 = lda_u32(add64(v464, splat64(72u64 as u64)), v445);
																																										v468 = ceq_r(v466, splat(0u32 as u32));
																																										v469 = bic_r(v445, v468);
																																										v470 = any(&v469);
																																										if v470 {
																																											'b96: {
																																												v476 = lda_u64(v70, v469);
																																												v478 = lda_u32(add64(v476, splat64(80u64 as u64)), v469);
																																												v479 = lda_u64(v74, v469);
																																												v483 = ceq_r(v478, (lo::<2, 4>(shr64(v479, (32u64 as u32) % 64))));
																																												v484 = and_r(v469, v483);
																																												v485 = bic_r(v469, v483);
																																												v486 = any(&v484);
																																												if v486 {
																																													v493 = lda_u64(add64(a0, splat64(88u64 as u64)), v484);
																																													v494 = lda_u64(v70, v484);
																																													v496 = lda_u32(add64(v494, splat64(84u64 as u64)), v484);
																																													v498 = sub64(v493, cat_w(v496, R([vdupq_n_u32(0); 2])));
																																													v501 = v498;
																																													break 'b96;
																																												} else {
																																													v501 = splat64(v27 as u64);
																																													break 'b96;
																																												}
																																											}
																																											'b101: {
																																												v502 = any(&v485);
																																												if v502 {
																																													'b104: {
																																														v504 = lda_u64(v70, v485);
																																														v506 = lda_u32(add64(v504, splat64(80u64 as u64)), v485);
																																														v508 = ceq_r(v506, splat(0u32 as u32));
																																														v509 = bic_r(v485, v508);
																																														v510 = any(&v509);
																																														if v510 {
																																															'b105: {
																																																v516 = lda_u64(v70, v509);
																																																v518 = lda_u32(add64(v516, splat64(88u64 as u64)), v509);
																																																v519 = lda_u64(v74, v509);
																																																v523 = ceq_r(v518, (lo::<2, 4>(shr64(v519, (32u64 as u32) % 64))));
																																																v524 = and_r(v509, v523);
																																																v525 = bic_r(v509, v523);
																																																v526 = any(&v524);
																																																if v526 {
																																																	v533 = lda_u64(add64(a0, splat64(96u64 as u64)), v524);
																																																	v534 = lda_u64(v70, v524);
																																																	v536 = lda_u32(add64(v534, splat64(92u64 as u64)), v524);
																																																	v538 = sub64(v533, cat_w(v536, R([vdupq_n_u32(0); 2])));
																																																	v541 = v538;
																																																	break 'b105;
																																																} else {
																																																	v541 = splat64(v27 as u64);
																																																	break 'b105;
																																																}
																																															}
																																															'b110: {
																																																v542 = any(&v525);
																																																if v542 {
																																																	'b113: {
																																																		v544 = lda_u64(v70, v525);
																																																		v546 = lda_u32(add64(v544, splat64(88u64 as u64)), v525);
																																																		v548 = ceq_r(v546, splat(0u32 as u32));
																																																		v549 = bic_r(v525, v548);
																																																		v550 = any(&v549);
																																																		if v550 {
																																																			'b114: {
																																																				v556 = lda_u64(v70, v549);
																																																				v558 = lda_u32(add64(v556, splat64(96u64 as u64)), v549);
																																																				v559 = lda_u64(v74, v549);
																																																				v563 = ceq_r(v558, (lo::<2, 4>(shr64(v559, (32u64 as u32) % 64))));
																																																				v564 = and_r(v549, v563);
																																																				v565 = bic_r(v549, v563);
																																																				v566 = any(&v564);
																																																				if v566 {
																																																					v573 = lda_u64(add64(a0, splat64(104u64 as u64)), v564);
																																																					v574 = lda_u64(v70, v564);
																																																					v576 = lda_u32(add64(v574, splat64(100u64 as u64)), v564);
																																																					v578 = sub64(v573, cat_w(v576, R([vdupq_n_u32(0); 2])));
																																																					v581 = v578;
																																																					break 'b114;
																																																				} else {
																																																					v581 = splat64(v27 as u64);
																																																					break 'b114;
																																																				}
																																																			}
																																																			'b119: {
																																																				v582 = any(&v565);
																																																				if v582 {
																																																					'b122: {
																																																						v584 = lda_u64(v70, v565);
																																																						v586 = lda_u32(add64(v584, splat64(96u64 as u64)), v565);
																																																						v588 = ceq_r(v586, splat(0u32 as u32));
																																																						v589 = bic_r(v565, v588);
																																																						v590 = any(&v589);
																																																						if v590 {
																																																							'b123: {
																																																								v596 = lda_u64(v70, v589);
																																																								v598 = lda_u32(add64(v596, splat64(104u64 as u64)), v589);
																																																								v599 = lda_u64(v74, v589);
																																																								v603 = ceq_r(v598, (lo::<2, 4>(shr64(v599, (32u64 as u32) % 64))));
																																																								v604 = and_r(v589, v603);
																																																								v605 = bic_r(v589, v603);
																																																								v606 = any(&v604);
																																																								if v606 {
																																																									v613 = lda_u64(add64(a0, splat64(112u64 as u64)), v604);
																																																									v614 = lda_u64(v70, v604);
																																																									v616 = lda_u32(add64(v614, splat64(108u64 as u64)), v604);
																																																									v618 = sub64(v613, cat_w(v616, R([vdupq_n_u32(0); 2])));
																																																									v621 = v618;
																																																									break 'b123;
																																																								} else {
																																																									v621 = splat64(v27 as u64);
																																																									break 'b123;
																																																								}
																																																							}
																																																							'b128: {
																																																								v622 = any(&v605);
																																																								if v622 {
																																																									'b131: {
																																																										v624 = lda_u64(v70, v605);
																																																										v626 = lda_u32(add64(v624, splat64(104u64 as u64)), v605);
																																																										v628 = ceq_r(v626, splat(0u32 as u32));
																																																										v629 = bic_r(v605, v628);
																																																										v630 = any(&v629);
																																																										if v630 {
																																																											'b132: {
																																																												v636 = lda_u64(v70, v629);
																																																												v638 = lda_u32(add64(v636, splat64(112u64 as u64)), v629);
																																																												v639 = lda_u64(v74, v629);
																																																												v643 = ceq_r(v638, (lo::<2, 4>(shr64(v639, (32u64 as u32) % 64))));
																																																												v644 = and_r(v629, v643);
																																																												v645 = bic_r(v629, v643);
																																																												v646 = any(&v644);
																																																												if v646 {
																																																													v653 = lda_u64(add64(a0, splat64(120u64 as u64)), v644);
																																																													v654 = lda_u64(v70, v644);
																																																													v656 = lda_u32(add64(v654, splat64(116u64 as u64)), v644);
																																																													v658 = sub64(v653, cat_w(v656, R([vdupq_n_u32(0); 2])));
																																																													v661 = v658;
																																																													break 'b132;
																																																												} else {
																																																													v661 = splat64(v27 as u64);
																																																													break 'b132;
																																																												}
																																																											}
																																																											'b137: {
																																																												v662 = any(&v645);
																																																												if v662 {
																																																													'b140: {
																																																														v664 = lda_u64(v70, v645);
																																																														v666 = lda_u32(add64(v664, splat64(112u64 as u64)), v645);
																																																														v668 = ceq_r(v666, splat(0u32 as u32));
																																																														v669 = bic_r(v645, v668);
																																																														v670 = any(&v669);
																																																														if v670 {
																																																															'b141: {
																																																																v676 = lda_u64(v70, v669);
																																																																v678 = lda_u32(add64(v676, splat64(120u64 as u64)), v669);
																																																																v679 = lda_u64(v74, v669);
																																																																v683 = ceq_r(v678, (lo::<2, 4>(shr64(v679, (32u64 as u32) % 64))));
																																																																v684 = and_r(v669, v683);
																																																																v685 = bic_r(v669, v683);
																																																																v686 = any(&v684);
																																																																if v686 {
																																																																	v693 = lda_u64(add64(a0, splat64(128u64 as u64)), v684);
																																																																	v694 = lda_u64(v70, v684);
																																																																	v696 = lda_u32(add64(v694, splat64(124u64 as u64)), v684);
																																																																	v698 = sub64(v693, cat_w(v696, R([vdupq_n_u32(0); 2])));
																																																																	v701 = v698;
																																																																	break 'b141;
																																																																} else {
																																																																	v701 = splat64(v27 as u64);
																																																																	break 'b141;
																																																																}
																																																															}
																																																															'b146: {
																																																																v702 = any(&v685);
																																																																if v702 {
																																																																	'b149: {
																																																																		v704 = lda_u64(v70, v685);
																																																																		v706 = lda_u32(add64(v704, splat64(120u64 as u64)), v685);
																																																																		v708 = ceq_r(v706, splat(0u32 as u32));
																																																																		v709 = bic_r(v685, v708);
																																																																		v710 = any(&v709);
																																																																		if v710 {
																																																																			'b150: {
																																																																				v716 = lda_u64(v70, v709);
																																																																				v718 = lda_u32(add64(v716, splat64(128u64 as u64)), v709);
																																																																				v719 = lda_u64(v74, v709);
																																																																				v723 = ceq_r(v718, (lo::<2, 4>(shr64(v719, (32u64 as u32) % 64))));
																																																																				v724 = and_r(v709, v723);
																																																																				v725 = bic_r(v709, v723);
																																																																				v726 = any(&v724);
																																																																				if v726 {
																																																																					v733 = lda_u64(add64(a0, splat64(136u64 as u64)), v724);
																																																																					v734 = lda_u64(v70, v724);
																																																																					v736 = lda_u32(add64(v734, splat64(132u64 as u64)), v724);
																																																																					v738 = sub64(v733, cat_w(v736, R([vdupq_n_u32(0); 2])));
																																																																					v741 = v738;
																																																																					break 'b150;
																																																																				} else {
																																																																					v741 = splat64(v27 as u64);
																																																																					break 'b150;
																																																																				}
																																																																			}
																																																																			'b155: {
																																																																				v742 = any(&v725);
																																																																				if v742 {
																																																																					'b158: {
																																																																						v744 = lda_u64(v70, v725);
																																																																						v746 = lda_u32(add64(v744, splat64(128u64 as u64)), v725);
																																																																						v748 = ceq_r(v746, splat(0u32 as u32));
																																																																						v749 = bic_r(v725, v748);
																																																																						v750 = any(&v749);
																																																																						if v750 {
																																																																							'b159: {
																																																																								v756 = lda_u64(v70, v749);
																																																																								v758 = lda_u32(add64(v756, splat64(136u64 as u64)), v749);
																																																																								v759 = lda_u64(v74, v749);
																																																																								v763 = ceq_r(v758, (lo::<2, 4>(shr64(v759, (32u64 as u32) % 64))));
																																																																								v764 = and_r(v749, v763);
																																																																								v765 = bic_r(v749, v763);
																																																																								v766 = any(&v764);
																																																																								if v766 {
																																																																									v773 = lda_u64(add64(a0, splat64(144u64 as u64)), v764);
																																																																									v774 = lda_u64(v70, v764);
																																																																									v776 = lda_u32(add64(v774, splat64(140u64 as u64)), v764);
																																																																									v778 = sub64(v773, cat_w(v776, R([vdupq_n_u32(0); 2])));
																																																																									v781 = v778;
																																																																									break 'b159;
																																																																								} else {
																																																																									v781 = splat64(v27 as u64);
																																																																									break 'b159;
																																																																								}
																																																																							}
																																																																							'b164: {
																																																																								v782 = any(&v765);
																																																																								if v782 {
																																																																									'b167: {
																																																																										v784 = lda_u64(v70, v765);
																																																																										v786 = lda_u32(add64(v784, splat64(136u64 as u64)), v765);
																																																																										v788 = ceq_r(v786, splat(0u32 as u32));
																																																																										v789 = bic_r(v765, v788);
																																																																										v790 = any(&v789);
																																																																										if v790 {
																																																																											'b168: {
																																																																												v796 = lda_u64(v70, v789);
																																																																												v798 = lda_u32(add64(v796, splat64(144u64 as u64)), v789);
																																																																												v799 = lda_u64(v74, v789);
																																																																												v803 = ceq_r(v798, (lo::<2, 4>(shr64(v799, (32u64 as u32) % 64))));
																																																																												v804 = and_r(v789, v803);
																																																																												v805 = bic_r(v789, v803);
																																																																												v806 = any(&v804);
																																																																												if v806 {
																																																																													v813 = lda_u64(add64(a0, splat64(152u64 as u64)), v804);
																																																																													v814 = lda_u64(v70, v804);
																																																																													v816 = lda_u32(add64(v814, splat64(148u64 as u64)), v804);
																																																																													v818 = sub64(v813, cat_w(v816, R([vdupq_n_u32(0); 2])));
																																																																													v821 = v818;
																																																																													break 'b168;
																																																																												} else {
																																																																													v821 = splat64(v27 as u64);
																																																																													break 'b168;
																																																																												}
																																																																											}
																																																																											'b173: {
																																																																												v822 = any(&v805);
																																																																												if v822 {
																																																																													'b176: {
																																																																														v824 = lda_u64(v70, v805);
																																																																														v826 = lda_u32(add64(v824, splat64(144u64 as u64)), v805);
																																																																														v828 = ceq_r(v826, splat(0u32 as u32));
																																																																														v829 = bic_r(v805, v828);
																																																																														v830 = any(&v829);
																																																																														if v830 {
																																																																															'b177: {
																																																																																v836 = lda_u64(v70, v829);
																																																																																v838 = lda_u32(add64(v836, splat64(152u64 as u64)), v829);
																																																																																v839 = lda_u64(v74, v829);
																																																																																v843 = ceq_r(v838, (lo::<2, 4>(shr64(v839, (32u64 as u32) % 64))));
																																																																																v844 = and_r(v829, v843);
																																																																																v845 = bic_r(v829, v843);
																																																																																v846 = any(&v844);
																																																																																if v846 {
																																																																																	v853 = lda_u64(add64(a0, splat64(160u64 as u64)), v844);
																																																																																	v854 = lda_u64(v70, v844);
																																																																																	v856 = lda_u32(add64(v854, splat64(156u64 as u64)), v844);
																																																																																	v858 = sub64(v853, cat_w(v856, R([vdupq_n_u32(0); 2])));
																																																																																	v861 = v858;
																																																																																	break 'b177;
																																																																																} else {
																																																																																	v861 = splat64(v27 as u64);
																																																																																	break 'b177;
																																																																																}
																																																																															}
																																																																															'b180: {
																																																																																v862 = any(&v845);
																																																																																if v862 {
																																																																																	v864 = bsl_w(v845, splat64(0u64 as u64), v861);
																																																																																	v867 = v864;
																																																																																	break 'b180;
																																																																																} else {
																																																																																	v867 = v861;
																																																																																	break 'b180;
																																																																																}
																																																																															}
																																																																															v868 = bsl_w(v829, v867, splat64(0u64 as u64));
																																																																															v849 = v868;
																																																																															break 'b176;
																																																																														} else {
																																																																															v849 = splat64(0u64 as u64);
																																																																															break 'b176;
																																																																														}
																																																																													}
																																																																													v850 = bsl_w(v805, v849, v821);
																																																																													v833 = v850;
																																																																													break 'b173;
																																																																												} else {
																																																																													v833 = v821;
																																																																													break 'b173;
																																																																												}
																																																																											}
																																																																											v834 = bsl_w(v789, v833, splat64(0u64 as u64));
																																																																											v809 = v834;
																																																																											break 'b167;
																																																																										} else {
																																																																											v809 = splat64(0u64 as u64);
																																																																											break 'b167;
																																																																										}
																																																																									}
																																																																									v810 = bsl_w(v765, v809, v781);
																																																																									v793 = v810;
																																																																									break 'b164;
																																																																								} else {
																																																																									v793 = v781;
																																																																									break 'b164;
																																																																								}
																																																																							}
																																																																							v794 = bsl_w(v749, v793, splat64(0u64 as u64));
																																																																							v769 = v794;
																																																																							break 'b158;
																																																																						} else {
																																																																							v769 = splat64(0u64 as u64);
																																																																							break 'b158;
																																																																						}
																																																																					}
																																																																					v770 = bsl_w(v725, v769, v741);
																																																																					v753 = v770;
																																																																					break 'b155;
																																																																				} else {
																																																																					v753 = v741;
																																																																					break 'b155;
																																																																				}
																																																																			}
																																																																			v754 = bsl_w(v709, v753, splat64(0u64 as u64));
																																																																			v729 = v754;
																																																																			break 'b149;
																																																																		} else {
																																																																			v729 = splat64(0u64 as u64);
																																																																			break 'b149;
																																																																		}
																																																																	}
																																																																	v730 = bsl_w(v685, v729, v701);
																																																																	v713 = v730;
																																																																	break 'b146;
																																																																} else {
																																																																	v713 = v701;
																																																																	break 'b146;
																																																																}
																																																															}
																																																															v714 = bsl_w(v669, v713, splat64(0u64 as u64));
																																																															v689 = v714;
																																																															break 'b140;
																																																														} else {
																																																															v689 = splat64(0u64 as u64);
																																																															break 'b140;
																																																														}
																																																													}
																																																													v690 = bsl_w(v645, v689, v661);
																																																													v673 = v690;
																																																													break 'b137;
																																																												} else {
																																																													v673 = v661;
																																																													break 'b137;
																																																												}
																																																											}
																																																											v674 = bsl_w(v629, v673, splat64(0u64 as u64));
																																																											v649 = v674;
																																																											break 'b131;
																																																										} else {
																																																											v649 = splat64(0u64 as u64);
																																																											break 'b131;
																																																										}
																																																									}
																																																									v650 = bsl_w(v605, v649, v621);
																																																									v633 = v650;
																																																									break 'b128;
																																																								} else {
																																																									v633 = v621;
																																																									break 'b128;
																																																								}
																																																							}
																																																							v634 = bsl_w(v589, v633, splat64(0u64 as u64));
																																																							v609 = v634;
																																																							break 'b122;
																																																						} else {
																																																							v609 = splat64(0u64 as u64);
																																																							break 'b122;
																																																						}
																																																					}
																																																					v610 = bsl_w(v565, v609, v581);
																																																					v593 = v610;
																																																					break 'b119;
																																																				} else {
																																																					v593 = v581;
																																																					break 'b119;
																																																				}
																																																			}
																																																			v594 = bsl_w(v549, v593, splat64(0u64 as u64));
																																																			v569 = v594;
																																																			break 'b113;
																																																		} else {
																																																			v569 = splat64(0u64 as u64);
																																																			break 'b113;
																																																		}
																																																	}
																																																	v570 = bsl_w(v525, v569, v541);
																																																	v553 = v570;
																																																	break 'b110;
																																																} else {
																																																	v553 = v541;
																																																	break 'b110;
																																																}
																																															}
																																															v554 = bsl_w(v509, v553, splat64(0u64 as u64));
																																															v529 = v554;
																																															break 'b104;
																																														} else {
																																															v529 = splat64(0u64 as u64);
																																															break 'b104;
																																														}
																																													}
																																													v530 = bsl_w(v485, v529, v501);
																																													v513 = v530;
																																													break 'b101;
																																												} else {
																																													v513 = v501;
																																													break 'b101;
																																												}
																																											}
																																											v514 = bsl_w(v469, v513, splat64(0u64 as u64));
																																											v489 = v514;
																																											break 'b95;
																																										} else {
																																											v489 = splat64(0u64 as u64);
																																											break 'b95;
																																										}
																																									}
																																									v490 = bsl_w(v445, v489, v461);
																																									v473 = v490;
																																									break 'b92;
																																								} else {
																																									v473 = v461;
																																									break 'b92;
																																								}
																																							}
																																							v474 = bsl_w(v429, v473, splat64(0u64 as u64));
																																							v449 = v474;
																																							break 'b86;
																																						} else {
																																							v449 = splat64(0u64 as u64);
																																							break 'b86;
																																						}
																																					}
																																					v450 = bsl_w(v405, v449, v421);
																																					v433 = v450;
																																					break 'b83;
																																				} else {
																																					v433 = v421;
																																					break 'b83;
																																				}
																																			}
																																			v434 = bsl_w(v389, v433, splat64(0u64 as u64));
																																			v409 = v434;
																																			break 'b77;
																																		} else {
																																			v409 = splat64(0u64 as u64);
																																			break 'b77;
																																		}
																																	}
																																	v410 = bsl_w(v365, v409, v381);
																																	v393 = v410;
																																	break 'b74;
																																} else {
																																	v393 = v381;
																																	break 'b74;
																																}
																															}
																															v394 = bsl_w(v349, v393, splat64(0u64 as u64));
																															v369 = v394;
																															break 'b68;
																														} else {
																															v369 = splat64(0u64 as u64);
																															break 'b68;
																														}
																													}
																													v370 = bsl_w(v325, v369, v341);
																													v353 = v370;
																													break 'b65;
																												} else {
																													v353 = v341;
																													break 'b65;
																												}
																											}
																											v354 = bsl_w(v309, v353, splat64(0u64 as u64));
																											v329 = v354;
																											break 'b59;
																										} else {
																											v329 = splat64(0u64 as u64);
																											break 'b59;
																										}
																									}
																									v330 = bsl_w(v285, v329, v301);
																									v313 = v330;
																									break 'b56;
																								} else {
																									v313 = v301;
																									break 'b56;
																								}
																							}
																							v314 = bsl_w(v269, v313, splat64(0u64 as u64));
																							v289 = v314;
																							break 'b50;
																						} else {
																							v289 = splat64(0u64 as u64);
																							break 'b50;
																						}
																					}
																					v290 = bsl_w(v245, v289, v261);
																					v273 = v290;
																					break 'b47;
																				} else {
																					v273 = v261;
																					break 'b47;
																				}
																			}
																			v274 = bsl_w(v229, v273, splat64(0u64 as u64));
																			v249 = v274;
																			break 'b41;
																		} else {
																			v249 = splat64(0u64 as u64);
																			break 'b41;
																		}
																	}
																	v250 = bsl_w(v205, v249, v221);
																	v233 = v250;
																	break 'b38;
																} else {
																	v233 = v221;
																	break 'b38;
																}
															}
															v234 = bsl_w(v189, v233, splat64(0u64 as u64));
															v209 = v234;
															break 'b32;
														} else {
															v209 = splat64(0u64 as u64);
															break 'b32;
														}
													}
													v210 = bsl_w(v165, v209, v181);
													v193 = v210;
													break 'b29;
												} else {
													v193 = v181;
													break 'b29;
												}
											}
											v194 = bsl_w(v149, v193, splat64(0u64 as u64));
											v169 = v194;
											break 'b23;
										} else {
											v169 = splat64(0u64 as u64);
											break 'b23;
										}
									}
									v170 = bsl_w(v125, v169, v141);
									v153 = v170;
									break 'b20;
								} else {
									v153 = v141;
									break 'b20;
								}
							}
							v154 = bsl_w(v104, v153, splat64(0u64 as u64));
							v129 = v154;
							break 'b14;
						} else {
							v129 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					v130 = bsl_w(v81, v129, v96);
					v108 = v130;
					break 'b11;
				} else {
					v108 = v96;
					break 'b11;
				}
			}
			v109 = lda_u64(v74, v67);
			v114 = bsl_w(v67, add64(add64(v108, cat_w((lo::<2, 4>(v109)), R([vdupq_n_u32(0); 2]))), splat64(320u64 as u64)), splat64(0u64 as u64));
			v85 = v114;
			break 'b5;
		} else {
			v85 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v85;
}

/// `delta_key_col`, called.
pub(super) unsafe fn i7264ee5ec439bb26(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 2]);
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
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v14);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v38, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v38, v37);
										break 'b17;
									}
								} else {
									(v67, v68) = (v38, v37);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v68, v67);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v14, v13);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `clif_f16_number`, called.
pub(super) unsafe fn i7277ad11ecad6da1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ida08f98a584afc66(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

