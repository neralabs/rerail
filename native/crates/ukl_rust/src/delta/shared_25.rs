//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_header_inner`, called.
pub(super) unsafe fn i7020350e21839412(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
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
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			iabbf8399027a1577(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(8u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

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

/// `merge_enc_inner`, called.
pub(super) unsafe fn i7062c6d4b3c40e3e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i1862f181968fd6ff(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i41e13724f9ecd78b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i6d6158d992a95397(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_sort_items_inner`, called.
pub(super) unsafe fn i707efd0ec69af551(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i14c743bff6c81e91(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `chains_finish_items_inner`, called.
pub(super) unsafe fn i707f80c69a6eafcb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `k0_pass_keep_items_inner`, called.
pub(super) unsafe fn i709604ba9adcecee(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `wave_retract_clear_items`'s chunk of every lane.
pub(super) unsafe fn i70e9aabb62ffe781(cx: Cx) {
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
	i173394294d992690(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i70f70d4cfcda0a1b(cx: Cx) {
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
	i340ac1a88ef94814(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_count_items`'s chunk of every lane.
pub(super) unsafe fn i71142c7b20dc3417(cx: Cx) {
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
	i9ce1482b594bdab3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_places_inner`, called.
pub(super) unsafe fn i713818013497be22(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v233: R<4>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v112 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v66, v69, true);
				v114 = fla((cx.fp as u64).wrapping_add(145920), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(145920), &v99, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v99, 208);
				v117 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v123 = fla((cx.fp as u64).wrapping_add(35328), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(129536), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(129536), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v132 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(126464), 64);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i1862f181968fd6ff(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v133, v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(152064), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(152064), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v146 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v147 = fla((cx.fp as u64).wrapping_add(37660), 104);
				v148 = ld_u32(((cx.fp as u64).wrapping_add(37660)) as *const u8, iota(0), 104);
				v150 = lda_u32(add64(v144, splat64(36u64 as u64)), v99);
				v152 = cne_r(v150, splat(0u32 as u32));
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, v146, v148);
				v155 = fla((cx.fp as u64).wrapping_add(20152), 208);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 208);
				v157 = i0b4bfaabadba1270(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v156);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v159 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v161 = lda_u32(add64(v159, splat64(4u64 as u64)), v99);
				v164 = clt_r(v80, mul_r(v157, v161));
				v165 = and_r(v99, v164);
				v166 = any(&v165);
				if v166 {
					v169 = fla((cx.fp as u64).wrapping_add(44544), 472);
					i266441543dbdf9f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v111, v129);
					v171 = fla((cx.fp as u64).wrapping_add(163328), 472);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(163328), &v165, 472);
					i5f3ec32ddc5e1c83(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v111, v129, v169, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v177 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v179 = lda_u32(add64(v177, splat64(0u64 as u64)), v99);
				v181 = clt_r(v80, v179);
				v182 = and_r(v99, v181);
				v183 = any(&v182);
				if v183 {
					i45527adc071155fc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v182, v111, v117, v129, v80);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v188 = fla((cx.fp as u64).wrapping_add(59648), 216);
				i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
				v190 = fla((cx.fp as u64).wrapping_add(141824), 216);
				cpyb((cx.fp as u64).wrapping_add(59648), (cx.fp as u64).wrapping_add(141824), &v99, 216);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(59648)) as *const u8, iota(0), 216);
				v193 = fla((cx.fp as u64).wrapping_add(66560), 216);
				i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
				cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(141824), &v99, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v198 = add_r(v192, v197);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v200 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v99);
				v205 = clt_r(v80, mul_r(v198, v202));
				v206 = and_r(v99, v205);
				v207 = any(&v206);
				if v207 {
					v209 = fla((cx.fp as u64).wrapping_add(73472), 472);
					i266441543dbdf9f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v206, v111, v129);
					v211 = fla((cx.fp as u64).wrapping_add(163328), 472);
					cpyb((cx.fp as u64).wrapping_add(73472), (cx.fp as u64).wrapping_add(163328), &v206, 472);
					ie1a8ff38033664a2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v206, v129, v130, v209, v154, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v216 = fla((cx.fp as u64).wrapping_add(88576), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
			cpyb((cx.fp as u64).wrapping_add(88576), (cx.fp as u64).wrapping_add(141824), &v99, 216);
			v219 = ld_u32(((cx.fp as u64).wrapping_add(88576)) as *const u8, iota(0), 216);
			v220 = fla((cx.fp as u64).wrapping_add(95488), 472);
			i266441543dbdf9f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111, v129);
			v222 = fla((cx.fp as u64).wrapping_add(163328), 472);
			cpyb((cx.fp as u64).wrapping_add(95488), (cx.fp as u64).wrapping_add(163328), &v99, 472);
			v225 = ld_u32(((cx.fp as u64).wrapping_add(95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v229 = clt_r(v80, mul_r(v219, add_r(v225, splat(1u32 as u32))));
			v230 = and_r(v99, v229);
			v231 = any(&v230);
			if v231 {
				v233 = fla((cx.fp as u64).wrapping_add(110592), 472);
				i266441543dbdf9f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v230, v111, v129);
				cpyb((cx.fp as u64).wrapping_add(110592), (cx.fp as u64).wrapping_add(163328), &v230, 472);
				i1bbfc23d0c6a9b2b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v230, v129, v130, v233, v154, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xany`, called.
pub(super) unsafe fn i715f8c374ed7a0c3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	'b5: {
		v3 = k;
		v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
		v18 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
		v22 = lda_u32(add64(v18, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v23 = i460ab4a4671f98b6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v16, v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(192u64 as u64));
			v31 = lda_u64(v30, v27);
			v32 = lda_u64(v30, v27);
			v34 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
			v36 = lda_u32(add64(v32, splat64(324u64 as u64)), v27);
			v43 = lda_u32(add64(v31, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v36, v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
			v45 = i66647a9b4924b9ac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v27, a0, v23, a2, v43);
			v47 = ceq_r(v45, splat(4294967295u32 as u32));
			v48 = and_r(v27, v47);
			v49 = orr_r(v26, v48);
			v50 = bic_r(v27, v49);
			v51 = any(&v50);
			if v51 {
				v56 = fla((cx.fp as u64).wrapping_add(9216), 352);
				v57 = fla((cx.fp as u64).wrapping_add(20480), 352);
				iaabebb02a1d9b16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v50, a0, a1, v23, v45);
				v59 = fla((cx.fp as u64).wrapping_add(65536), 352);
				cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(65536), &v50, 352);
				cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20480), &v50, 352);
				v62 = i69c70cd3e59f2730(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v50, v56);
				(v65, v66, v67, v68) = (v50, v62, splat(if false { u32::MAX } else { 0 }), v49);
				'l6: loop {
					'b11: {
						v69 = any(&v65);
						if v69 {
							v77 = cne_r(v66, splat(4294967295u32 as u32));
							v78 = and_r(v65, v77);
							v79 = any(&v78);
							if v79 {
								v82 = i6b81587d999e0b5b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v78, a0, a1, v23, v45, v66);
								v83 = v82;
								v84 = and_r(v78, v83);
								v85 = bsl_r(v84, splat(if true { u32::MAX } else { 0 }), v67);
								v86 = orr_r(v68, v84);
								v87 = bic_r(v78, v86);
								v88 = any(&v87);
								if v88 {
									v91 = i69c70cd3e59f2730(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v87, v56);
									v92 = bsl_r(v87, v91, v66);
									(v65, v66, v67, v68) = (v87, v92, v85, v86);
									continue 'l6;
								} else {
									(v71, v72) = (v86, v85);
									break 'b11;
								}
							} else {
								(v71, v72) = (v68, v67);
								break 'b11;
							}
						} else {
							(v71, v72) = (v68, v67);
							break 'b11;
						}
					}
					v73 = bic_r(v50, v71);
					v74 = bsl_r(v73, splat(if false { u32::MAX } else { 0 }), v72);
					v54 = v74;
					break 'b5;
				}
			} else {
				v54 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v54;
}

/// `semi_row`, called.
pub(super) unsafe fn i717ec8837d5b19c4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v15: i32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v51: i32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v91: R<2>;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v134: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v15 = 0i32;
		v18 = (cx.fp as u64).wrapping_add(6656);
		v19 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v21 as u32)));
		v24 = (cx.fp as u64).wrapping_add(9988);
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
		v29 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v31 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v29 as u64) as *const u8, (v31 as u64) as *mut u8, 8);
		core::ptr::copy((v31 as u64) as *const u8, (v18 as u64) as *mut u8, 8);
		v34 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v37 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v45 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v29 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		core::ptr::copy((v45 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v49 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v49 != 0u32)) as i32);
		v52 = (((v18 as u64)) as *const u32).read_unaligned();
		v53 = i7570ba5a65e98a4a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, splat64(a0 as u64), splat(v52 as u32), a3);
		v54 = (cx.fp as u64).wrapping_add(6660);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v56 = i7570ba5a65e98a4a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, splat64(a0 as u64), splat(v55 as u32), a3);
		v59 = and_r(v53, ceq_r(v56, R([vdupq_n_u32(0); 2])));
		v60 = and_r(v0, v59);
		v61 = any(&v60);
		if v61 {
			'b6: {
				v63 = (((v18 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v60, splat(v63 as u32));
				v65 = (!a2);
				if v65 {
					v91 = splat(if v65 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v74 = (((v34 as u64)) as *const u32).read_unaligned();
					v76 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v77 = (((v18 as u64)) as *const u32).read_unaligned();
					v79 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v80 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, splat(v77 as u32), a3);
					v81 = fla((cx.fp as u64).wrapping_add(16128), 80);
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, v80);
					v83 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v60, 80);
					v85 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, v81, a3, splat(v79 as u32));
					v86 = i4e1f7eb826e51407(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a0, v74, v76, v85);
					v89 = bsl_r(v60, cne_r(and_r(v86, splat(1)), splat(v51 as u32)), splat(if v65 { u32::MAX } else { 0 }));
					v91 = v89;
					break 'b6;
				}
			}
			v92 = v91;
			v93 = bic_r(v60, v92);
			v94 = bsl_r(v93, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v68, v69) = (v60, v94);
			break 'b5;
		} else {
			(v68, v69) = (v6, splat(v15 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = bic_r(v0, v68);
		v71 = any(&v70);
		if v71 {
			'b14: {
				v96 = ceq_r(v53, R([vdupq_n_u32(0); 2]));
				v98 = and_r(v56, v96);
				v99 = and_r(v70, v98);
				v100 = any(&v99);
				if v100 {
					'b15: {
						v105 = (((v54 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v99, splat(v105 as u32));
						v107 = (!a2);
						if v107 {
							v134 = splat(if v107 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v116 = (cx.fp as u64).wrapping_add(7172);
							v117 = (((v116 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v120 = (((v54 as u64)) as *const u32).read_unaligned();
							v122 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v123 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, splat(v120 as u32), a3);
							v124 = fla((cx.fp as u64).wrapping_add(16128), 80);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, v123);
							v126 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v99, 80);
							v128 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, v124, a3, splat(v122 as u32));
							v129 = i4e1f7eb826e51407(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v99, a0, v117, v119, v128);
							v132 = bsl_r(v99, cne_r(and_r(v129, splat(1)), splat(v51 as u32)), splat(if v107 { u32::MAX } else { 0 }));
							v134 = v132;
							break 'b15;
						}
					}
					v135 = v134;
					v136 = bic_r(v99, v135);
					v138 = bsl_r(v99, bsl_r(v136, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v69);
					v139 = orr_r(v68, v99);
					(v110, v111) = (v139, v138);
					break 'b14;
				} else {
					(v110, v111) = (v68, v69);
					break 'b14;
				}
			}
			v112 = bic_r(v70, v110);
			v113 = any(&v112);
			if v113 {
				v143 = orr_r(v96, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v144 = and_r(v112, v143);
				v145 = bsl_r(v144, splat((0i64 as i32) as u32), v111);
				v146 = orr_r(v110, v144);
				v147 = bic_r(v112, v146);
				v148 = any(&v147);
				if v148 {
					v151 = (((v54 as u64)) as *const u32).read_unaligned();
					sta_u32(a4, v147, splat(v151 as u32));
					v153 = (((v54 as u64)) as *const u32).read_unaligned();
					v155 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v156 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, splat(v153 as u32), a3);
					v157 = fla((cx.fp as u64).wrapping_add(16128), 80);
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, v156);
					v159 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v147, 80);
					v161 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, v157, a3, splat(v155 as u32));
					v162 = (((v34 as u64)) as *const u32).read_unaligned();
					v163 = a1.wrapping_add(44u64);
					v164 = (((v163 as u64)) as *const u32).read_unaligned();
					v165 = i4e1f7eb826e51407(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v162, v164, v161);
					v166 = (cx.fp as u64).wrapping_add(7172);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = (((v163 as u64)) as *const u32).read_unaligned();
					v169 = i4e1f7eb826e51407(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v167, v168, v161);
					v170 = and_r(v169, splat(1));
					v173 = ceq_r(v170, and_r(v165, splat(1)));
					v174 = and_r(v147, v173);
					v175 = bsl_r(v174, splat((0i64 as i32) as u32), v145);
					v176 = orr_r(v146, v174);
					v177 = bic_r(v147, v176);
					v179 = cne_r(v170, splat(v51 as u32));
					v180 = bic_r(v177, v179);
					v182 = bsl_r(v177, bsl_r(v180, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v175);
					v103 = v182;
					break 'b11;
				} else {
					v103 = v145;
					break 'b11;
				}
			} else {
				v103 = v111;
				break 'b11;
			}
		} else {
			v103 = v69;
			break 'b11;
		}
	}
	return v103;
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn i71a01fbfe08f12b9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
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
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: bool;
	let mut v158: u32;
	let mut v159: bool;
	let mut v154: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v163: R<2>;
	let mut v261: bool;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v263: R<4>;
	let mut v175: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v278: bool;
	let mut v379: u64;
	let mut v380: u64;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v280: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: u32;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: u32;
	let mut v229: R<2>;
	let mut v333: bool;
	let mut v327: bool;
	let mut v230: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v376: R<2>;
	let mut v232: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<4>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v252: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v372: R<2>;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 2]);
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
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
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			v125 = cne_r(v93, splat(0u32 as u32));
			v126 = and_r(v112, v125);
			v127 = orr_r(v111, v126);
			v128 = bic_r(v112, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v133 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v141 == 4u32)) {
						'b18: {
							v148 = (((v137.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 == 0u32);
							if v149 {
								v161 = v149;
								break 'b18;
							} else {
								v158 = (((v137.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v159 = (v158 != 0u32);
								v161 = v159;
								break 'b18;
							}
						}
						if v161 {
							v163 = orr_r(v127, v128);
							(v152, v153) = (v42, v163);
							break 'b17;
						} else {
							if v129 {
								v167 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v169 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
								(v172, v173, v174) = (v128, splat(0u32 as u32), splat(v40 as u32));
								'l28: loop {
									v175 = any(&v172);
									if v175 {
										v178 = clt_r(v173, splat(v143 as u32));
										v179 = and_r(v172, v178);
										v180 = any(&v179);
										if v180 {
											'b46: {
												v183 = mul_r(splat(8u32 as u32), v173);
												v186 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v183, splat(5u32 as u32))));
												v188 = add64(splat64(v137 as u64), cat_w(v186, R([vdupq_n_u32(0); 2])));
												v189 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v179, v186), 1);
												v192 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v183, splat(2u32 as u32))));
												v195 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v179, v192), 1);
												v196 = cne_r(v195, splat(0u32 as u32));
												v197 = (v167 == 1u32);
												if v197 {
													v201 = bsl_r(v179, ceq_r(v189, splat(1u32 as u32)), splat(if v197 { u32::MAX } else { 0 }));
													v204 = v201;
													break 'b46;
												} else {
													v204 = splat(if v197 { u32::MAX } else { 0 });
													break 'b46;
												}
											}
											'b55: {
												v205 = v204;
												v206 = and_r(v179, v205);
												v209 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v183, splat(4u32 as u32))));
												v212 = ld_u32(base_on(&v206, 0u64.wrapping_add((v137 as u64))), ix_on(v206, v209), 1);
												v215 = and_r(v204, ceq_r(v212, splat(v169 as u32)));
												v216 = and_r(v179, v215);
												v217 = bic_r(v179, v215);
												v218 = any(&v216);
												if v218 {
													v220 = v196;
													v221 = and_r(v216, v220);
													v222 = bic_r(v216, v220);
													v224 = bsl_r(v222, splat(5u32 as u32), bsl_r(v221, splat(2u32 as u32), v174));
													v225 = (words2(v224)[first(&v216) & 7] as u32);
													{ let i = words2(v186); stj_u32(v216, splat(v225 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v229 = v224;
													break 'b55;
												} else {
													v229 = v174;
													break 'b55;
												}
											}
											'b66: {
												v230 = any(&v217);
												if v230 {
													'b69: {
														v232 = (v167 == 2u32);
														if v232 {
															v239 = bsl_r(v217, ceq_r(v189, splat(3u32 as u32)), splat(if v232 { u32::MAX } else { 0 }));
															v242 = v239;
															break 'b69;
														} else {
															v242 = splat(if v232 { u32::MAX } else { 0 });
															break 'b69;
														}
													}
													v244 = and_r(v242, v196);
													v245 = and_r(v217, v244);
													v246 = any(&v245);
													if v246 {
														{ let i = words2(v186); stj_u32(v245, splat(6u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b66;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											v235 = bic_r(v179, v127);
											v236 = any(&v235);
											if v236 {
												v252 = bsl_r(v235, add_r(v173, splat(1u32 as u32)), v173);
												(v172, v173, v174) = (v235, v252, v229);
												continue 'l28;
											} else {
												(v152, v153) = (v128, v127);
												break 'b17;
											}
										} else {
											(v152, v153) = (v128, v127);
											break 'b17;
										}
									} else {
										(v152, v153) = (v128, v127);
										break 'b17;
									}
								}
							} else {
								(v152, v153) = (v128, v127);
								break 'b17;
							}
						}
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					(v257, v258, v259, v260) = (v152, splat(0u32 as u32), splat(v40 as u32), splat64(0u64 as u64));
					'l23: loop {
						'b31: {
							v261 = any(&v257);
							if v261 {
								v268 = clt_r(v258, splat(8u32 as u32));
								v269 = and_r(v257, v268);
								v270 = any(&v269);
								if v270 {
									(v275, v276, v277) = (v269, splat(0u32 as u32), splat(0u32 as u32));
									'l34: loop {
										'b45: {
											v278 = any(&v275);
											if v278 {
												v290 = clt_r(v276, splat(v143 as u32));
												v291 = and_r(v275, v290);
												v292 = any(&v291);
												if v292 {
													v295 = iad160a0878844619(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v291, v134, v137, v276, v139, v141);
													v297 = ceq_r(v295, v258);
													v298 = and_r(v291, v297);
													v300 = bsl_r(v298, add_r(v277, splat(1u32 as u32)), v277);
													v301 = bic_r(v291, v153);
													v302 = any(&v301);
													if v302 {
														v306 = bsl_r(v301, add_r(v276, splat(1u32 as u32)), v276);
														(v275, v276, v277) = (v301, v306, v300);
														continue 'l34;
													} else {
														v280 = v300;
														break 'b45;
													}
												} else {
													v280 = v277;
													break 'b45;
												}
											} else {
												v280 = v277;
												break 'b45;
											}
										}
										'b54: {
											v281 = bic_r(v269, v153);
											v283 = ceq_r(v280, splat(0u32 as u32));
											v284 = and_r(v281, v283);
											v285 = bic_r(v281, v284);
											v286 = bic_r(v285, v153);
											v287 = any(&v286);
											if v287 {
												v309 = add_r(splat(2u32 as u32), v258);
												v313 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v286, v309), 4);
												v314 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v286, v65, v313);
												v315 = (words2(v280)[first(&v286) & 7] as u32);
												v316 = i4dc65c94c56a6d10(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v286, v314, v315);
												v318 = ceq_r(v316, splat(4294967295u32 as u32));
												v319 = and_r(v286, v318);
												v320 = bic_r(v286, v318);
												v322 = bsl_r(v320, v316, bsl_r(v319, splat(268435455u32 as u32), v259));
												(v329, v330, v331, v332) = (v286, splat(0u32 as u32), v322, v260);
												'l53: loop {
													v333 = any(&v329);
													if v333 {
														v336 = clt_r(v330, splat(v143 as u32));
														v337 = and_r(v329, v336);
														v338 = any(&v337);
														if v338 {
															'b72: {
																v341 = iad160a0878844619(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v337, v134, v137, v330, v139, v141);
																v343 = cne_r(v341, v258);
																v344 = and_r(v337, v343);
																v345 = bic_r(v337, v344);
																v346 = bic_r(v345, v153);
																v347 = any(&v346);
																if v347 {
																	v353 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v330), splat(3u32 as u32))));
																	{ let i = words2(v353); stj_u32(v346, v331, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v358 = cne_r(v331, splat(268435455u32 as u32));
																	v359 = and_r(v346, v358);
																	v361 = bsl_r(v359, add_r(v331, splat(1u32 as u32)), v331);
																	v363 = bsl_w(v359, add64(v332, splat64(1u64 as u64)), v332);
																	(v366, v367) = (v361, v363);
																	break 'b72;
																} else {
																	(v366, v367) = (v331, v332);
																	break 'b72;
																}
															}
															v368 = bic_r(v337, v153);
															v369 = any(&v368);
															if v369 {
																v372 = bsl_r(v368, add_r(v330, splat(1u32 as u32)), v330);
																(v329, v330, v331, v332) = (v368, v372, v366, v367);
																continue 'l53;
															} else {
																(v325, v326) = (v322, v367);
																break 'b54;
															}
														} else {
															(v325, v326) = (v322, v332);
															break 'b54;
														}
													} else {
														(v325, v326) = (v322, v332);
														break 'b54;
													}
												}
											} else {
												(v325, v326) = (v259, v260);
												break 'b54;
											}
										}
										v327 = any(&v281);
										if v327 {
											v376 = bsl_r(v281, add_r(v258, splat(1u32 as u32)), v258);
											(v257, v258, v259, v260) = (v281, v376, v325, v326);
											continue 'l23;
										} else {
											v263 = v326;
											break 'b31;
										}
									}
								} else {
									v263 = v260;
									break 'b31;
								}
							} else {
								v263 = v260;
								break 'b31;
							}
						}
						v264 = bic_r(v152, v153);
						v265 = any(&v264);
						if v265 {
							v379 = v137.wrapping_add(344u64);
							v380 = (((v379 as u64)) as *const u64).read_unaligned();
							(((v379 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v380 as u64), v263))[last(&v264)] as u64));
							return ;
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

/// `runs_index`, called.
pub(super) unsafe fn i71d5ef36ad1eff10(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v200: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v244: bool;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v169: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v184: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v329: R<4>;
	let mut v331: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<4>;
	let mut v348: R<2>;
	let mut v196: R<2>;
	let mut v288: R<2>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v299: R<2>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v310: R<2>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v321: R<2>;
	let mut v326: R<2>;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v23 = 0u64;
	v24 = 0u32;
	v40 = (l64(a0)[first(&v18) & 7] as u64);
	v42 = eq64(a0, splat64(v40 as u64));
	v43 = bic_r(v18, v42);
	v44 = any(&v43);
	if v44 {
		v46 = i939def55fc13cfdc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v48 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v50 = add64(a0, v48);
		v52 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v54 = and_r((lo::<2, 4>(v46)), v52);
		(v58, v59, v60, v61, v62) = (v18, v54, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v65 = add64(v50, mul64(cat_w(v59, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v66 = { let a = l64(v65); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v67 = bsl_r(v58, v66, v60);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v58, v69);
				v71 = any(&v70);
				if v71 {
					v74 = { let a = l64(v65); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v75 = bsl_r(v70, v74, v67);
					v77 = ceq_r(v75, splat(0u32 as u32));
					v78 = and_r(v70, v77);
					v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), v61);
					v80 = orr_r(v62, v78);
					v81 = bic_r(v70, v80);
					v83 = ceq_r(v75, splat(4294967295u32 as u32));
					v84 = and_r(v81, v83);
					(v87, v88, v89, v90) = (v80, v84, v75, v79);
					break 'b6;
				} else {
					(v87, v88, v89, v90) = (v62, v22, v67, v61);
					break 'b6;
				}
			}
			'b9: {
				v91 = bic_r(v58, v87);
				v92 = bic_r(v91, v88);
				v93 = any(&v92);
				if v93 {
					v96 = i995fb9ed6e3c0a18(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v92, a0, sub_r(v89, splat(1u32 as u32)), a1);
					v97 = v96;
					v98 = and_r(v92, v97);
					v99 = orr_r(v87, v98);
					v100 = bic_r(v92, v99);
					v101 = bic_r(v100, v88);
					v104 = bsl_r(v101, and_r(add_r(v59, splat(1u32 as u32)), v52), v59);
					(v107, v108) = (v99, v104);
					break 'b9;
				} else {
					(v107, v108) = (v87, v59);
					break 'b9;
				}
			}
			v109 = bic_r(v58, v107);
			v110 = any(&v109);
			if v110 {
				(v58, v59, v60, v61, v62) = (v109, v108, v67, v90, v107);
				continue 'l3;
			} else {
				'b15: {
					v114 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v116 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32(add64(a0, add64(v114, v116)), v18, v108);
					v121 = v90;
					v122 = and_r(v18, v121);
					v123 = any(&v122);
					if v123 {
						v126 = lda_u32(add64(a0, splat64(344u64 as u64)), v122);
						(v134, v135, v136, v137, v138) = (v122, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v23 as u64));
						'l14: loop {
							v139 = any(&v134);
							if v139 {
								v142 = clt_r(v135, v126);
								v143 = and_r(v134, v142);
								v144 = any(&v143);
								if v144 {
									'b30: {
										v151 = lda_u64(add64(a0, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v135)), R([vdupq_n_u32(0); 2]))), v143);
										v153 = eq64(v151, splat64(0u64 as u64));
										v154 = and_r(v143, v153);
										v155 = bic_r(v143, v154);
										v156 = any(&v155);
										if v156 {
											v159 = v151;
											v160 = add64(a0, v159);
											v161 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v155, a0, a1, v135);
											v169 = bsl_r(v155, and_r((lo::<2, 4>(shr64(mul64(v161, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v52), v136);
											v172 = add64(v160, mul64(cat_w(v169, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v174 = { let a = l64(v172); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v155); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v175 = bsl_r(v155, v174, v137);
											v176 = v159;
											v184 = bsl_w(v155, mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v138);
											sta_u32(add64(a0, add64(v184, v116)), v155, v175);
											(v191, v192, v193) = (v169, v175, v184);
											break 'b30;
										} else {
											(v191, v192, v193) = (v136, v137, v138);
											break 'b30;
										}
									}
									if v144 {
										v196 = bsl_r(v143, add_r(v135, splat(1u32 as u32)), v135);
										(v134, v135, v136, v137, v138) = (v143, v196, v191, v192, v193);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v130 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v131 = and_r(v18, v130);
					v132 = any(&v131);
					if v132 {
						v200 = lda_u32(add64(a0, splat64(344u64 as u64)), v131);
						(v236, v237, v238, v239, v240, v241, v242, v243) = (v131, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l22: loop {
							v244 = any(&v236);
							if v244 {
								v247 = clt_r(v237, v200);
								v248 = and_r(v236, v247);
								v249 = any(&v248);
								if v249 {
									'b38: {
										v252 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v248, a0, a1, v237);
										v253 = v252;
										v257 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), v237), R([vdupq_n_u32(0); 2]))), v248);
										v259 = ceq_r(v257, splat(1u32 as u32));
										v260 = v253;
										v262 = eor_r(v260, splat64(9223372036854775808u64 as u64));
										v263 = v259;
										v264 = and_r(v248, v263);
										v265 = bic_r(v248, v263);
										v267 = bsl_r(v264, (lo::<2, 4>(v262)), v238);
										v271 = bsl_r(v265, eor_r(((lo::<2, 4>(v260))), splat(2147483648u32 as u32)), v267);
										v275 = bsl_r(v265, splat(0u32 as u32), bsl_r(v264, (lo::<2, 4>(shr64(v262, (32u64 as u32) % 64))), v239));
										v276 = add64(a0, splat64(776u64 as u64));
										v279 = add64(v276, cat_w(mul_r(splat(16u32 as u32), v237), R([vdupq_n_u32(0); 2])));
										v280 = { let a = l64(v279); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v281 = bsl_r(v248, v280, v240);
										v283 = clt_r(v271, v281);
										v284 = and_r(v248, v283);
										v285 = any(&v284);
										if v285 {
											{ let a = l64(v279); let xs = words2(v271); let ys = [0; 8]; let b = bits(&v284); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v291 = add64(v279, splat64(4u64 as u64));
										v292 = { let a = l64(v291); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v293 = bsl_r(v248, v292, v241);
										v295 = cgt_r(v271, v293);
										v296 = and_r(v248, v295);
										v297 = any(&v296);
										if v297 {
											{ let a = l64(v291); let xs = words2(v271); let ys = [0; 8]; let b = bits(&v296); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v302 = add64(v279, splat64(8u64 as u64));
										v303 = { let a = l64(v302); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v304 = bsl_r(v248, v303, v242);
										v306 = clt_r(v275, v304);
										v307 = and_r(v248, v306);
										v308 = any(&v307);
										if v308 {
											{ let a = l64(v302); let xs = words2(v275); let ys = [0; 8]; let b = bits(&v307); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v313 = add64(v279, splat64(12u64 as u64));
										v314 = { let a = l64(v313); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v315 = bsl_r(v248, v314, v243);
										v317 = cgt_r(v275, v315);
										v318 = and_r(v248, v317);
										v319 = any(&v318);
										if v319 {
											{ let a = l64(v313); let xs = words2(v275); let ys = [0; 8]; let b = bits(&v318); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v249 {
										v326 = bsl_r(v248, add_r(v237, splat(1u32 as u32)), v237);
										(v236, v237, v238, v239, v240, v241, v242, v243) = (v248, v326, v271, v275, v281, v293, v304, v315);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v204 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v206 = add64(a0, v204);
					v209 = add64(v206, mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v211 = { let a = l64(v209); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v214 = v211;
					v215 = ceq_r(v214, splat((0i64 as i32) as u32));
					v218 = and_r(v215, cne_r(a2, splat((0i64 as i32) as u32)));
					v219 = bic_r(v18, v218);
					v220 = bsl_r(v219, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v221 = cne_r(v214, splat((0i64 as i32) as u32));
					v225 = and_r(v221, ceq_r(add_r(v214, a2), splat((0i64 as i32) as u32)));
					v226 = bic_r(v18, v225);
					v230 = sub_r(v220, bsl_r(v226, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v232 = cne_r(v230, splat((0i64 as i32) as u32));
					v233 = and_r(v18, v232);
					v234 = any(&v233);
					if v234 {
						v329 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v329); let xs = words2(v230); let ys = [0; 8]; let b = bits(&v233); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v335 = mul64(v46, sx64(a2));
				v336 = add64(a0, splat64(636u64 as u64));
				v337 = lo::<2, 4>(v335);
				v338 = { let a = l64(v336); let xs = words2(v337); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v341 = clt_r(add_r(v338, v337), v338);
				v342 = bic_r(v18, v341);
				v343 = bsl_r(v342, splat(0u32 as u32), splat(1u32 as u32));
				v344 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v344); let xs = words2(add_r((lo::<2, 4>(shr64(v335, (32u64 as u32) % 64))), v343)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			}
		}
	} else {
		i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v40, a1, a2);
		return ;
	}
}

/// `k0_pass_stmts_inner`, called.
pub(super) unsafe fn i71d9aca42aa1af79(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v10: R<2>;
	let mut v42: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v175: u32;
	let mut v166: u32;
	let mut v167: u32;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v182: u32;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v172: u32;
	let mut v173: u32;
	let mut v205: bool;
	let mut v189: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v236: bool;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	v10 = k;
	v42 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(8704);
	v59 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v128);
				v130 = (cx.fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 400u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v83, 2u32, splat64(((v148.wrapping_add(40u32.wrapping_mul(v153)) as u64)) as u64));
			v159 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
			v160 = and_r(v10, v159);
			v161 = bic_r(v10, v160);
			v162 = any(&v161);
			if v162 {
				'b23: {
					if v162 {
						if ((0u32 < v84)) {
							(v166, v167) = (0u32, 0u32);
							'l24: loop {
								v172 = (((v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
								v173 = v167.wrapping_add(v172);
								if v162 {
									v189 = v166.wrapping_add(1u32);
									if v162 {
										if ((v189 < v84)) {
											(v166, v167) = (v189, v173);
											continue 'l24;
										} else {
											v175 = v173;
											break 'b23;
										}
									} else {
										v175 = v173;
										break 'b23;
									}
								} else {
									v175 = v173;
									break 'b23;
								}
							}
						} else {
							v175 = 0u32;
							break 'b23;
						}
					} else {
						v175 = 0u32;
						break 'b23;
					}
				}
				v176 = fla((cx.fp as u64).wrapping_add(22528), 168);
				v177 = fla((cx.fp as u64).wrapping_add(27904), 168);
				i607663bbedcfcbdf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v161, v58, v134, v137, v84);
				v179 = fla((cx.fp as u64).wrapping_add(47104), 168);
				cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(47104), &v161, 168);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(27904), &v161, 168);
				v182 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v161, v58, v134, v84);
				(v197, v198, v199, v200, v201, v202, v203, v204) = (v161, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v175 as u32), splat(v42 as u32), splat(v42 as u32));
				'l25: loop {
					v205 = any(&v197);
					if v205 {
						v208 = clt_r(v198, splat(v182 as u32));
						v209 = and_r(v197, v208);
						v210 = any(&v209);
						if v210 {
							'b38: {
								v213 = add_r(v198, a30);
								v214 = clt_r(v213, splat(v182 as u32));
								v215 = v214;
								v216 = and_r(v209, v215);
								v217 = any(&v216);
								if v217 {
									v220 = i29b31b33e54a7096(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v216, v176, v213);
									v221 = bsl_r(v216, v220, v214);
									v224 = v221;
									break 'b38;
								} else {
									v224 = v214;
									break 'b38;
								}
							}
							'b41: {
								v225 = fla((cx.fp as u64).wrapping_add(34304), 8);
								v226 = v224;
								v227 = and_r(v209, v226);
								v228 = bic_r(v209, v226);
								v230 = bsl_r(v228, splat(0u32 as u32), bsl_r(v227, splat(1u32 as u32), v199));
								v231 = fla((cx.fp as u64).wrapping_add(34560), 8);
								i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v230, a30, a31, a27);
								v233 = fla((cx.fp as u64).wrapping_add(38400), 8);
								cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(38400), &v209, 8);
								cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(34560), &v209, 8);
								v236 = any(&v227);
								if v236 {
									v238 = bsl_r(v227, splat(v148 as u32), v200);
									v239 = (((v144 as u64)) as *const u32).read_unaligned();
									v240 = bsl_r(v227, splat(v239 as u32), v201);
									v242 = add_r(v238, mul_r(splat(32u32 as u32), v240));
									v243 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
									v248 = add_r(v242, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v202, v243)), splat(0u32 as u32))));
									{ let i = words2(v248); stj_u32(v227, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v252 = bsl_r(v227, splat(v148 as u32), v203);
									v253 = (((v144 as u64)) as *const u32).read_unaligned();
									v254 = bsl_r(v227, splat(v253 as u32), v204);
									v256 = add_r(v252, mul_r(splat(32u32 as u32), v254));
									v257 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
									v262 = add_r(v256, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v202, v257)), splat(1u32 as u32))));
									{ let i = words2(v262); stj_u32(v227, v213, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									(v268, v269, v270, v271) = (v238, v240, v252, v254);
									break 'b41;
								} else {
									(v268, v269, v270, v271) = (v200, v201, v203, v204);
									break 'b41;
								}
							}
							v272 = fla((cx.fp as u64).wrapping_add(34308), 8);
							v273 = ld_u32(((cx.fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
							v275 = bsl_r(v209, add_r(v202, v273), v202);
							v276 = bic_r(v209, v160);
							v277 = any(&v276);
							if v277 {
								v280 = bsl_r(v276, add_r(v198, splat(a31 as u32)), v198);
								(v197, v198, v199, v200, v201, v202, v203, v204) = (v276, v280, v230, v268, v269, v275, v270, v271);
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
		}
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

/// `clif_f16_end_stated`, called.
pub(super) unsafe fn i72426c7700b768bc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ifc391f5f2d0f815f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = idfa25b10608f6038(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = id936070a1b151071(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_end_rel`, called.
pub(super) unsafe fn i72a0af7dab6c2ec9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
		v19 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v12, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v20 = i665373ce041e52d0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i207960e22f088395(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a0, v19, splat(a4 as u32));
			v30 = lda_u32(add64(a0, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
			v31 = i460ab4a4671f98b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v23, a1, v30);
			v32 = bsl_r(v23, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v35;
}

