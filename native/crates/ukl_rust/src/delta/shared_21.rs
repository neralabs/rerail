//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_encwords_items_inner`, called.
pub(super) unsafe fn i4709353d143819f2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = ic42c1007152df39e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `text_len`, called.
pub(super) unsafe fn i4773ab774a6cd578(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: R<4>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v28: R<2>;
	v0 = k;
	v5 = 0u32;
	v6 = fla((cx.fp as u64).wrapping_add(768), 4);
	v8 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v5 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(1024), 4);
			v17 = i57b1956a00cd4f86(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, a0, v6, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `wv_lost`, called.
pub(super) unsafe fn i478410cd4117bdd7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i4169d8f9ef8486f9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `ch_next_step`, called.
#[inline(never)]
pub(super) unsafe fn i47ea1d40516c4a2c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v19 = fla((cx.fp as u64).wrapping_add(40704), 368);
			v20 = fla((cx.fp as u64).wrapping_add(52480), 368);
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v2, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(94208), 368);
			cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v2, 368);
			v25 = fla((cx.fp as u64).wrapping_add(41008), 368);
			{ let i = words2(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(40984), 368);
			{ let i = words2(iota(0)); stj_u64(v2, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(40968), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(40976), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(64512), 368);
			cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((cx.fp as u64).wrapping_add(20736), 368);
			cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v2, 368);
			v38 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 2u32);
							v56 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 3u32);
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 2])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = i03682af15171aed7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wave_gate_lowest`'s chunk of every lane.
pub(super) unsafe fn i47f185d6685e9a5b(cx: Cx) {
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
	i04e03ab2c65a03a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_reads_from`, called.
pub(super) unsafe fn i4809e0cb19bd3ce1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `packed_perm`, called.
pub(super) unsafe fn i489c0e2f195a2a59(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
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
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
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
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `work_of`, called.
pub(super) unsafe fn i48db5d7714964cb4(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(3072), 64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v26 as u64), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v29, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v47, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v53, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v61, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v64, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	return ;
}

/// `chains_place_items`'s chunk of every lane.
pub(super) unsafe fn i49312c07d298362d(cx: Cx) {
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
	if0b58611eb371171(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i499a1d1447ef29ab(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i6a385537b31c0147(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wv_crows`, called.
pub(super) unsafe fn i49d0be3367254e01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `merge_places_inner`, called.
pub(super) unsafe fn i49d83090d88bf4fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v238: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v136 = (((v126 as u64)) as *const u32).read_unaligned();
				v137 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v136);
				v138 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v140 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v140);
				v142 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v103);
				v147 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, splat64(v141 as u64), v115, v146);
				v149 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				v153 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v155 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v157 = lda_u32(add64(v135, splat64(36u64 as u64)), v103);
				v159 = cne_r(v157, splat(0u32 as u32));
				v160 = bic_r(v103, v159);
				v161 = bsl_r(v160, v153, v155);
				v162 = iea22d3136f54a87d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v122);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v164 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v103);
				v169 = clt_r(v84, mul_r(v162, v166));
				v170 = and_r(v103, v169);
				v171 = any(&v170);
				if v171 {
					v174 = fla((cx.fp as u64).wrapping_add(45056), 480);
					i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64));
					v176 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v170, 480);
					i23fa9ff3438699e1(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64), v174, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v182 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v103);
				v186 = clt_r(v84, v184);
				v187 = and_r(v103, v186);
				v188 = any(&v187);
				if v188 {
					i96b71dc4f96dbd17(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v187, v115, v125, splat64(v137 as u64), v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v193 = fla((cx.fp as u64).wrapping_add(60416), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				v195 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v198 = fla((cx.fp as u64).wrapping_add(67328), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v202 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v84, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((cx.fp as u64).wrapping_add(74240), 480);
					i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v115, splat64(v137 as u64));
					v216 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v211, 480);
					ia39dd549a2a5dc3f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, splat64(v137 as u64), v138, v214, v161, v84);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v221 = fla((cx.fp as u64).wrapping_add(89600), 216);
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v103, 216);
			v224 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v225 = fla((cx.fp as u64).wrapping_add(96512), 480);
			i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115, splat64(v137 as u64));
			v227 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v103, 480);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v234 = clt_r(v84, mul_r(v224, add_r(v230, splat(1u32 as u32))));
			v235 = and_r(v103, v234);
			v236 = any(&v235);
			if v236 {
				v238 = fla((cx.fp as u64).wrapping_add(111872), 480);
				i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, v115, splat64(v137 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v235, 480);
				id17ded6b8dda642a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, splat64(v137 as u64), v138, v238, v161, v84);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_filter_write_items`'s chunk of every lane.
pub(super) unsafe fn i49da02ff8bbe9728(cx: Cx) {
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
	i4b2cfe0a7b1196b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn i49f235436e51a34f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = ibc425b5a4559a6af(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `po_key`, called.
pub(super) unsafe fn i49fa3c15f569dd84(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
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
			v37 = ib1b269ffa79b0317(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, splat64(v17 as u64), splat64(v19 as u64), a2);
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

/// `enc_pick`, called.
pub(super) unsafe fn i4a36384988ee532a(cx: Cx, k: R<2>, a0: u64) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (cx.fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (cx.fp as u64).wrapping_add(7936);
			v19 = (cx.fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (cx.fp as u64).wrapping_add(9984);
			i2d157e796636d34a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, v20, v21);
			v24 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (cx.fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (cx.fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (cx.fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (cx.fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (cx.fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (cx.fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (cx.fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (cx.fp as u64).wrapping_add(7940);
					v62 = (cx.fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (cx.fp as u64).wrapping_add(7944);
					v66 = (cx.fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (cx.fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (cx.fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (cx.fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (cx.fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (cx.fp as u64).wrapping_add(7940);
			v90 = (cx.fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (cx.fp as u64).wrapping_add(7944);
			v94 = (cx.fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (cx.fp as u64).wrapping_add(7948);
			v98 = (cx.fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (cx.fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (cx.fp as u64).wrapping_add(7940);
						v121 = (cx.fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (cx.fp as u64).wrapping_add(7960);
						v125 = (cx.fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (cx.fp as u64).wrapping_add(7968);
						v129 = (cx.fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (cx.fp as u64).wrapping_add(7976);
						v133 = (cx.fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (cx.fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (cx.fp as u64).wrapping_add(7940);
			v145 = (cx.fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (cx.fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `wv_level`, called.
pub(super) unsafe fn i4a8ce5faf5f308bf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v108: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v109: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v349: u32;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v233: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v275: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v289: R<4>;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<4>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v315: R<2>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v321: R<4>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v322: bool;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v343: R<2>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5) & 7] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5) & 7] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5) & 7] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
				v67 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v5);
				v76 = lda_u32(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
				v77 = fla((cx.fp as u64).wrapping_add(8960), 288);
				v78 = fla((cx.fp as u64).wrapping_add(38656), 288);
				v79 = orr_r(v44, v53);
				v80 = orr_r(v79, v48);
				v81 = any(&v80);
				if v81 {
					ifebcd17740a6679d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v5, a0, a1, a2, a4, a5, a3, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v88 = fla((cx.fp as u64).wrapping_add(76800), 288);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(76800), &v5, 288);
					break 'b6;
				} else {
					i077aa540b2fc7548(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v5, v31, v35, v40, v50, a5, v45, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v92 = fla((cx.fp as u64).wrapping_add(76800), 288);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(76800), &v5, 288);
					break 'b6;
				}
			}
			v95 = fla((cx.fp as u64).wrapping_add(48128), 288);
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(38656), &v5, 288);
			v97 = fla((cx.fp as u64).wrapping_add(18176), 288);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(18176), &v5, 288);
			(v101, v102, v103, v104, v105) = (v5, 0u32, v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v106 = any(&v101);
					if v106 {
						v112 = clt_r(splat(v102 as u32), v76);
						v113 = and_r(v101, v112);
						v114 = any(&v113);
						if v114 {
							'b17: {
								v117 = ia6b6c88f51b7cee3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, a1, v65, splat(v102 as u32));
								v119 = add64(a1, cat_w(v117, R([vdupq_n_u32(0); 2])));
								v120 = lda_u32(v119, v113);
								v121 = ceq_r(v120, splat(6u32 as u32));
								v124 = orr_r(v121, ceq_r(v120, splat(8u32 as u32)));
								v125 = and_r(v113, v124);
								v126 = orr_r(v103, v125);
								v127 = bic_r(v113, v126);
								v128 = any(&v127);
								if v128 {
									'b18: {
										v133 = add64(a1, cat_w(add_r(v117, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
										v134 = lda_u32(v133, v127);
										v135 = ceq_r(v134, splat(4294967295u32 as u32));
										v136 = v135;
										v137 = bic_r(v127, v136);
										v138 = any(&v137);
										if v138 {
											v147 = lda_u32(add64(a1, cat_w(add_r(v117, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v137);
											v150 = bsl_r(v137, cne_r(and_r(v147, splat(255u32 as u32)), splat(255u32 as u32)), v135);
											v153 = v150;
											break 'b18;
										} else {
											v153 = v135;
											break 'b18;
										}
									}
									'b23: {
										v154 = v153;
										v155 = bic_r(v127, v154);
										v156 = any(&v155);
										if v156 {
											v158 = lda_u32(v119, v155);
											v160 = bsl_r(v155, ceq_r(v158, splat(7u32 as u32)), v153);
											v163 = v160;
											break 'b23;
										} else {
											v163 = v153;
											break 'b23;
										}
									}
									v164 = v163;
									v165 = and_r(v127, v164);
									v166 = bic_r(v127, v165);
									v167 = any(&v166);
									if v167 {
										'b28: {
											v172 = lda_u32(add64(a1, cat_w(add_r(v117, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v166);
											v173 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v166, a2, v172);
											v174 = ceq_r(v173, splat(4294967295u32 as u32));
											v175 = v174;
											v176 = bic_r(v166, v175);
											v177 = any(&v176);
											if v177 {
												v186 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v176);
												v188 = bsl_r(v176, ceq_r(v186, splat(4294967295u32 as u32)), v174);
												v191 = v188;
												break 'b28;
											} else {
												v191 = v174;
												break 'b28;
											}
										}
										'b31: {
											v192 = v191;
											v193 = bic_r(v166, v192);
											v194 = any(&v193);
											if v194 {
												v202 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v193);
												v204 = lda_u32(add64(a2, splat64(324u64 as u64)), v193);
												v210 = lda_u32(add64(a2, cat_w(add_r(add_r(v204, mul_r(splat(128u32 as u32), v202)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
												v213 = bsl_r(v193, ceq_r(cne_r(v210, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v191);
												v216 = v213;
												break 'b31;
											} else {
												v216 = v191;
												break 'b31;
											}
										}
										v217 = v216;
										v218 = and_r(v166, v217);
										v219 = orr_r(v165, v218);
										v220 = bic_r(v166, v126);
										v221 = bic_r(v220, v219);
										v222 = any(&v221);
										if v222 {
											'b36: {
												v224 = lda_u32(v133, v221);
												v225 = add_r(splat(4u32 as u32), v224);
												v226 = lda_u32(v57, v221);
												v233 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v226, a5), v225))), R([vdupq_n_u32(0); 2]))), v221);
												v236 = add64(a1, cat_w(add_r(v117, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
												v237 = lda_u32(v236, v221);
												v241 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
												v242 = and_r(v221, v241);
												v243 = bic_r(v221, v241);
												v244 = any(&v242);
												if v244 {
													v247 = id30f4e7ee48f685f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v242, a2, a3, v173);
													v250 = v247;
													break 'b36;
												} else {
													v250 = splat(v18 as u32);
													break 'b36;
												}
											}
											'b39: {
												v251 = bsl_r(v243, splat(4294967295u32 as u32), v250);
												v252 = ceq_r(v251, splat(4294967295u32 as u32));
												v255 = and_r(v252, cne_r(and_r(v233, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v256 = v255;
												v257 = and_r(v221, v256);
												v258 = any(&v257);
												if v258 {
													v260 = iaa0b81d7e871c17c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v257, a2, a3, v173);
													v262 = bsl_r(v257, cne_r(v260, splat(4294967295u32 as u32)), v255);
													v265 = v262;
													break 'b39;
												} else {
													v265 = v255;
													break 'b39;
												}
											}
											'b42: {
												v266 = v265;
												v267 = and_r(v221, v266);
												v268 = bic_r(v221, v266);
												v269 = any(&v267);
												if v269 {
													v271 = iaa0b81d7e871c17c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v267, a2, a3, v173);
													v272 = iaa0b81d7e871c17c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v267, a2, a3, v173);
													v273 = lda_u64(a3, v267);
													v275 = lda_u32(add64(a3, splat64(32u64 as u64)), v267);
													v280 = lda_u32(add64(v273, mul64(cat_w(add_r(v275, v272), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v267);
													v281 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v267, a0, v280);
													v283 = lda_u32(add64(v281, splat64(344u64 as u64)), v267);
													v285 = i823bd4a18ad4a442(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v267, a0, a3, v271, v233, sub_r(v283, splat(1u32 as u32)));
													v286 = bsl_w(v267, v285, v104);
													v289 = v286;
													break 'b42;
												} else {
													v289 = v104;
													break 'b42;
												}
											}
											'b47: {
												v290 = any(&v268);
												if v290 {
													'b48: {
														v293 = cne_r(v251, splat(4294967295u32 as u32));
														v294 = and_r(v268, v293);
														v295 = bic_r(v268, v293);
														v296 = any(&v294);
														if v296 {
															v305 = lda_u64(a3, v294);
															v307 = lda_u32(add64(a3, splat64(32u64 as u64)), v294);
															v312 = lda_u32(add64(v305, mul64(cat_w(add_r(v307, v251), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v294);
															v313 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v294, a0, v312);
															v315 = lda_u32(add64(v313, splat64(344u64 as u64)), v294);
															v317 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v294, v313, v233, sub_r(v315, splat(1u32 as u32)));
															v318 = bsl_w(v294, v317, v289);
															v321 = v318;
															break 'b48;
														} else {
															v321 = v289;
															break 'b48;
														}
													}
													v322 = any(&v295);
													if v322 {
														v324 = lda_u32(v236, v295);
														v326 = and_r(R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
														v327 = lda_u32(v57, v295);
														v334 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v327, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v295);
														v336 = ieea01a38e864c8df(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v295, v77, v173, v326, v334);
														v343 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v295);
														v345 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v295, a0, v336, v233, sub_r(v343, splat(1u32 as u32)));
														v346 = bsl_w(v295, v345, v321);
														v299 = v346;
														break 'b47;
													} else {
														v299 = v321;
														break 'b47;
													}
												} else {
													v299 = v289;
													break 'b47;
												}
											}
											v301 = lt64s(v105, v299);
											v302 = and_r(v221, v301);
											v303 = bsl_w(v302, v299, v105);
											(v141, v142) = (v299, v303);
											break 'b17;
										} else {
											(v141, v142) = (v104, v105);
											break 'b17;
										}
									} else {
										(v141, v142) = (v104, v105);
										break 'b17;
									}
								} else {
									(v141, v142) = (v104, v105);
									break 'b17;
								}
							}
							if v128 {
								v349 = v102.wrapping_add(1u32);
								(v101, v102, v103, v104, v105) = (v127, v349, v126, v141, v142);
								continue 'l7;
							} else {
								v108 = v142;
								break 'b12;
							}
						} else {
							v108 = v105;
							break 'b12;
						}
					} else {
						v108 = v105;
						break 'b12;
					}
				}
				v109 = add64(v108, splat64((1i64 as i64) as u64));
				v85 = v109;
				break 'b5;
			}
		} else {
			v83 = i0daa878e5e95fd44(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v31, v35, v40, v45, v50, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `consolidate_passes_items_n`, called.
pub(super) unsafe fn i4a90993b80edc070(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		i75ef08ba90d77e6a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v15);
		v21 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `runs_first`, called.
pub(super) unsafe fn i4aaca7a011ea7b06(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `layer_entry`, called.
pub(super) unsafe fn i4ad48a693a569d99(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: i64;
	let mut v20: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<2, 4>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = ife144802480c39d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn i4b0a98dd1a7441df(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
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
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: bool;
	let mut v158: u32;
	let mut v159: bool;
	let mut v154: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v176: bool;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v275: bool;
	let mut v482: u64;
	let mut v483: u64;
	let mut v184: u32;
	let mut v189: u64;
	let mut v190: u32;
	let mut v196: u32;
	let mut v197: bool;
	let mut v198: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v288: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v213: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v303: u32;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v332: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: u32;
	let mut v231: u32;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v235: bool;
	let mut v327: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v474: u32;
	let mut v237: bool;
	let mut v352: u32;
	let mut v353: u64;
	let mut v354: u32;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v256: u32;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v372: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v383: u32;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v392: u32;
	let mut v398: u32;
	let mut v399: bool;
	let mut v400: bool;
	let mut v402: bool;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v466: u32;
	let mut v412: i32;
	let mut v417: i32;
	let mut v415: i32;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v463: u32;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v445: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v461: R<4>;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v71);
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
					v134 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v144 = (v141 == 4u32);
					if v144 {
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
						v162 = splat(if v161 { u32::MAX } else { 0 });
						v163 = and_r(v128, v162);
						v164 = orr_r(v127, v163);
						v165 = bic_r(v128, v164);
						v166 = any(&v165);
						if v166 {
							v169 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v171 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v174, v175) = (v165, 0u32);
							'l25: loop {
								v176 = any(&v174);
								if v176 {
									v179 = splat(if ((v175 < v143)) { u32::MAX } else { 0 });
									v180 = and_r(v174, v179);
									v181 = any(&v180);
									if v181 {
										'b42: {
											v184 = 8u32.wrapping_mul(v175);
											v189 = v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v184.wrapping_add(5u32))) as u64)));
											v190 = (((v189 as u64)) as *const u32).read_unaligned();
											v196 = (((v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v184.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v197 = (v196 != 0u32);
											v198 = (v169 == 1u32);
											if v198 {
												v202 = bsl_r(v180, splat(if ((v190 == 1u32)) { u32::MAX } else { 0 }), splat(if v198 { u32::MAX } else { 0 }));
												v205 = v202;
												break 'b42;
											} else {
												v205 = splat(if v198 { u32::MAX } else { 0 });
												break 'b42;
											}
										}
										'b53: {
											v206 = v205;
											v207 = and_r(v180, v206);
											v213 = (((base_on(&v207, (v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v184.wrapping_add(4u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v216 = and_r(v205, splat(if ((v213 == v171)) { u32::MAX } else { 0 }));
											v217 = and_r(v180, v216);
											v218 = bic_r(v180, v216);
											v219 = any(&v217);
											if v219 {
												v222 = splat(if ((!v197)) { u32::MAX } else { 0 });
												v223 = bic_r(v217, v222);
												v226 = splat(if ((4294967295u32.wrapping_sub(v196) <= v171)) { u32::MAX } else { 0 });
												v227 = bic_r(v223, v226);
												v229 = (words2(bsl_r(v227, splat(7u32 as u32), splat(2u32 as u32)))[first(&v223) & 7] as u32);
												v231 = (words2(bsl_r(v223, splat(v229 as u32), splat(5u32 as u32)))[first(&v217) & 7] as u32);
												(((v189 as u64)) as *mut u32).write_unaligned(v231);
												break 'b53;
											} else {
												break 'b53;
											}
										}
										'b67: {
											v235 = any(&v218);
											if v235 {
												'b72: {
													v237 = (v169 == 2u32);
													if v237 {
														v244 = bsl_r(v218, splat(if ((v190 == 3u32)) { u32::MAX } else { 0 }), splat(if v237 { u32::MAX } else { 0 }));
														v247 = v244;
														break 'b72;
													} else {
														v247 = splat(if v237 { u32::MAX } else { 0 });
														break 'b72;
													}
												}
												v249 = and_r(v247, splat(if v197 { u32::MAX } else { 0 }));
												v250 = and_r(v218, v249);
												v251 = any(&v250);
												if v251 {
													(((v189 as u64)) as *mut u32).write_unaligned(6u32);
													break 'b67;
												} else {
													break 'b67;
												}
											} else {
												break 'b67;
											}
										}
										v240 = bic_r(v180, v164);
										v241 = any(&v240);
										if v241 {
											v256 = v175.wrapping_add(1u32);
											(v174, v175) = (v240, v256);
											continue 'l25;
										} else {
											(v152, v153) = (v165, v164);
											break 'b17;
										}
									} else {
										(v152, v153) = (v165, v164);
										break 'b17;
									}
								} else {
									(v152, v153) = (v165, v164);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v165, v164);
							break 'b17;
						}
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					'b27: {
						if v154 {
							(v261, v262, v263) = (v152, 0u32, splat64(0u64 as u64));
							'l26: loop {
								(v271, v272, v273, v274) = (v261, 0u32, splat(0u32 as u32), splat(0u32 as u32));
								'l30: loop {
									'b41: {
										v275 = any(&v271);
										if v275 {
											v283 = splat(if ((v272 < v143)) { u32::MAX } else { 0 });
											v284 = and_r(v271, v283);
											v285 = any(&v284);
											if v285 {
												'b49: {
													v288 = i9717a8271118228b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v284, v134, v137, v272, v139, v141);
													v290 = splat(if ((v288 != v262)) { u32::MAX } else { 0 });
													v291 = and_r(v284, v290);
													v292 = bic_r(v284, v291);
													v293 = bic_r(v292, v153);
													v294 = any(&v293);
													if v294 {
														v303 = (((v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v272).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v305 = splat(if ((v303 != 6u32)) { u32::MAX } else { 0 });
														v306 = bic_r(v293, v305);
														v307 = bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32));
														v308 = (v303 == 6u32);
														v311 = splat(if ((v308 | ((v303 == 7u32)))) { u32::MAX } else { 0 });
														v312 = bic_r(v293, v311);
														v316 = bsl_r(v293, add_r(v273, add_r(v307, bsl_r(v312, splat(0u32 as u32), splat(1u32 as u32)))), v273);
														v317 = and_r(v293, v311);
														v319 = bsl_r(v317, add_r(v274, splat(1u32 as u32)), v274);
														(v322, v323) = (v316, v319);
														break 'b49;
													} else {
														(v322, v323) = (v273, v274);
														break 'b49;
													}
												}
												v324 = bic_r(v284, v153);
												v325 = any(&v324);
												if v325 {
													v327 = v272.wrapping_add(1u32);
													(v271, v272, v273, v274) = (v324, v327, v322, v323);
													continue 'l30;
												} else {
													(v277, v278) = (v323, v322);
													break 'b41;
												}
											} else {
												(v277, v278) = (v274, v273);
												break 'b41;
											}
										} else {
											(v277, v278) = (v274, v273);
											break 'b41;
										}
									}
									'b52: {
										v279 = bic_r(v261, v153);
										v280 = any(&v279);
										if v280 {
											'b56: {
												if v144 {
													(((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v262)) as u64))) as u64)) as *mut u32).write_unaligned((words2(v277)[last(&v279)] as u32));
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v342 = ceq_r(v278, splat(0u32 as u32));
											v343 = and_r(v279, v342);
											v344 = bic_r(v279, v343);
											v345 = bic_r(v344, v153);
											v346 = any(&v345);
											if v346 {
												v352 = (((v79.wrapping_add((((2u32.wrapping_add(v262) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v353 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v345, v65, v352);
												v354 = (words2(v278)[first(&v345) & 7] as u32);
												v355 = i792c6eec1cd60777(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v345, v353, v354);
												v357 = ceq_r(v355, splat(4294967295u32 as u32));
												v358 = bic_r(v345, v357);
												v359 = bsl_r(v358, v355, splat(268435455u32 as u32));
												if v346 {
													(v362, v363, v364) = (0u32, v359, v263);
													'l75: loop {
														(v368, v369, v370, v371) = (v345, 0u32, v363, v364);
														'l78: loop {
															'b83: {
																v372 = any(&v368);
																if v372 {
																	v378 = splat(if ((v369 < v143)) { u32::MAX } else { 0 });
																	v379 = and_r(v368, v378);
																	v380 = any(&v379);
																	if v380 {
																		'b90: {
																			v383 = i9717a8271118228b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v379, v134, v137, v369, v139, v141);
																			v385 = splat(if ((v383 != v262)) { u32::MAX } else { 0 });
																			v386 = and_r(v379, v385);
																			v387 = bic_r(v379, v386);
																			v388 = bic_r(v387, v153);
																			v389 = any(&v388);
																			if v389 {
																				'b93: {
																					v392 = 8u32.wrapping_mul(v369);
																					v398 = (((v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v392.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v399 = (v398 != 6u32);
																					v400 = (v398 == 6u32);
																					v402 = (v400 | ((v398 == 7u32)));
																					v403 = (v362 != 0u32);
																					if v403 {
																						v412 = (((!v402)) as i32);
																						v417 = v412;
																						break 'b93;
																					} else {
																						v415 = (((!v399)) as i32);
																						v417 = v415;
																						break 'b93;
																					}
																				}
																				v419 = splat(if ((v417 != 0)) { u32::MAX } else { 0 });
																				v420 = and_r(v388, v419);
																				v421 = orr_r(v386, v420);
																				v422 = bic_r(v388, v421);
																				v423 = bic_r(v422, v153);
																				v424 = any(&v423);
																				if v424 {
																					'b102: {
																						if v403 {
																							v428 = bsl_r(v423, splat(if v399 { u32::MAX } else { 0 }), splat(if v403 { u32::MAX } else { 0 }));
																							v431 = v428;
																							break 'b102;
																						} else {
																							v431 = splat(if v403 { u32::MAX } else { 0 });
																							break 'b102;
																						}
																					}
																					'b105: {
																						v432 = v431;
																						v433 = and_r(v423, v432);
																						v434 = bic_r(v423, v432);
																						v435 = any(&v433);
																						if v435 {
																							(((v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v392.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v370)[last(&v433)] as u32));
																							break 'b105;
																						} else {
																							break 'b105;
																						}
																					}
																					'b108: {
																						v445 = any(&v434);
																						if v445 {
																							(((v137.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v392.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v370)[last(&v434)] as u32));
																							break 'b108;
																						} else {
																							break 'b108;
																						}
																					}
																					v456 = cne_r(v370, splat(268435455u32 as u32));
																					v457 = and_r(v423, v456);
																					v459 = bsl_r(v457, add_r(v370, splat(1u32 as u32)), v370);
																					v461 = bsl_w(v457, add64(v371, splat64(1u64 as u64)), v371);
																					(v406, v407) = (v459, v461);
																					break 'b90;
																				} else {
																					(v406, v407) = (v370, v371);
																					break 'b90;
																				}
																			} else {
																				(v406, v407) = (v370, v371);
																				break 'b90;
																			}
																		}
																		v408 = bic_r(v379, v153);
																		v409 = any(&v408);
																		if v409 {
																			v463 = v369.wrapping_add(1u32);
																			(v368, v369, v370, v371) = (v408, v463, v406, v407);
																			continue 'l78;
																		} else {
																			(v374, v375) = (v406, v407);
																			break 'b83;
																		}
																	} else {
																		(v374, v375) = (v370, v371);
																		break 'b83;
																	}
																} else {
																	(v374, v375) = (v370, v371);
																	break 'b83;
																}
															}
															if v346 {
																v466 = v362.wrapping_add(1u32);
																if v346 {
																	if ((v466 < 2u32)) {
																		(v362, v363, v364) = (v466, v374, v375);
																		continue 'l75;
																	} else {
																		v332 = v375;
																		break 'b52;
																	}
																} else {
																	v332 = v375;
																	break 'b52;
																}
															} else {
																v332 = v375;
																break 'b52;
															}
														}
													}
												} else {
													v332 = v263;
													break 'b52;
												}
											} else {
												v332 = v263;
												break 'b52;
											}
										} else {
											v332 = v263;
											break 'b52;
										}
									}
									if v280 {
										v474 = v262.wrapping_add(1u32);
										if v280 {
											if ((v474 < 8u32)) {
												(v261, v262, v263) = (v279, v474, v332);
												continue 'l26;
											} else {
												v265 = v332;
												break 'b27;
											}
										} else {
											v265 = v332;
											break 'b27;
										}
									} else {
										v265 = v332;
										break 'b27;
									}
								}
							}
						} else {
							v265 = splat64(0u64 as u64);
							break 'b27;
						}
					}
					v266 = bic_r(v152, v153);
					v267 = any(&v266);
					if v267 {
						v482 = v137.wrapping_add(344u64);
						v483 = (((v482 as u64)) as *const u64).read_unaligned();
						(((v482 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v483 as u64), v265))[last(&v266)] as u64));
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

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn i4b2cfe0a7b1196b2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `rx_feed`, called.
pub(super) unsafe fn i4b33371561d572a2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) {
	let mut v10: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v173: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v201: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v220: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v244: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v303: bool;
	'b3: {
		v10 = k;
		v33 = add64(a0, splat64(40u64 as u64));
		v34 = lda_u32(v33, v10);
		v36 = ceq_r(v34, splat(0u32 as u32));
		v37 = and_r(v10, v36);
		v38 = bic_r(v10, v36);
		v39 = any(&v37);
		if v39 {
			icd836e4673ce6545(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v37, a0, a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v44 = any(&v38);
	if v44 {
		'b8: {
			v47 = ceq_r(v34, splat(1u32 as u32));
			v48 = and_r(v38, v47);
			v49 = bic_r(v38, v47);
			v50 = any(&v48);
			if v50 {
				v53 = add64(a0, splat64(56u64 as u64));
				v54 = cge_r(a1, splat(48u32 as u32));
				v57 = and_r(and_r(v54, cle_r(a1, splat(57u32 as u32))), splat(1));
				v58 = lda_u32(v53, v48);
				sta_u32(v53, v48, orr_r(v58, v57));
				sta_u32(v33, v48, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v64 = any(&v49);
		if v64 {
			'b13: {
				v66 = ceq_r(v34, splat(2u32 as u32));
				v69 = and_r(v66, ceq_r(a1, splat(63u32 as u32)));
				v70 = and_r(v49, v69);
				v71 = bic_r(v49, v69);
				v72 = any(&v70);
				if v72 {
					sta_u32(v33, v70, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v78 = any(&v71);
			if v78 {
				'b18: {
					v80 = ceq_r(v34, splat(3u32 as u32));
					v83 = and_r(v80, ceq_r(a1, splat(80u32 as u32)));
					v84 = and_r(v71, v83);
					v85 = bic_r(v71, v83);
					v86 = any(&v84);
					if v86 {
						sta_u32(v33, v84, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v92 = any(&v85);
				if v92 {
					'b23: {
						v94 = ceq_r(v34, splat(4u32 as u32));
						v95 = orr_r(v80, v94);
						v98 = and_r(v95, ceq_r(a1, splat(60u32 as u32)));
						v99 = and_r(v85, v98);
						v100 = bic_r(v85, v98);
						v101 = any(&v99);
						if v101 {
							sta_u32(v33, v99, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v107 = any(&v100);
					if v107 {
						'b28: {
							v111 = orr_r(orr_r(v66, v80), v94);
							v112 = and_r(v100, v111);
							v113 = bic_r(v100, v111);
							v114 = any(&v112);
							if v114 {
								icd836e4673ce6545(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v112, a0, a1);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v120 = any(&v113);
						if v120 {
							'b33: {
								v122 = ceq_r(v34, splat(5u32 as u32));
								v123 = ceq_r(a1, splat(61u32 as u32));
								v125 = orr_r(v123, ceq_r(a1, splat(33u32 as u32)));
								v126 = ceq_r(a1, splat(62u32 as u32));
								v129 = and_r(v122, orr_r(v125, v126));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v132 = any(&v130);
								if v132 {
									sta_u32(v33, v130, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v138 = any(&v131);
							if v138 {
								'b40: {
									v140 = v122;
									v141 = and_r(v131, v140);
									v142 = bic_r(v131, v140);
									v143 = any(&v141);
									if v143 {
										'b41: {
											sta_u32(v33, v141, splat(6u32 as u32));
											v147 = fla((cx.fp as u64).wrapping_add(4352), 40);
											cpy(at((cx.fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v141, 24);
											v149 = fla((cx.fp as u64).wrapping_add(4376), 40);
											v151 = lda_u32(add64(a2, splat64(8u64 as u64)), v141);
											{ let i = words2(iota(0)); stj_u32(v141, v151, |j| (((cx.fp as u64).wrapping_add(4376)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v153 = fla((cx.fp as u64).wrapping_add(4380), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4380)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v155 = fla((cx.fp as u64).wrapping_add(4384), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4384)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v157 = fla((cx.fp as u64).wrapping_add(4388), 40);
											{ let i = words2(iota(0)); stj_u32(v141, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4388)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
											v159 = fla((cx.fp as u64).wrapping_add(5632), 40);
											cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4352), &v141, 40);
											v161 = fla((cx.fp as u64).wrapping_add(1536), 40);
											cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v141, 40);
											cpy(l64(a0), at((cx.fp as u64).wrapping_add(1536), iota(0), 40), &v141, 40);
											v164 = add64(a0, splat64(60u64 as u64));
											sta_u32(v164, v141, splat(1u32 as u32));
											v166 = lda_u32(v164, v141);
											v167 = cne_r(v166, splat(0u32 as u32));
											v168 = v167;
											v169 = and_r(v141, v168);
											v170 = any(&v169);
											if v170 {
												v175 = i55d9ff74be4fd881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v169, a0);
												v178 = bsl_r(v169, ceq_r(v175, a1), v167);
												v181 = v178;
												break 'b41;
											} else {
												v181 = v167;
												break 'b41;
											}
										}
										sta_u32(v164, v141, and_r(v181, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v173 = any(&v142);
								if v173 {
									'b48: {
										v185 = ceq_r(v34, splat(6u32 as u32));
										v187 = and_r(v185, v126);
										v188 = and_r(v142, v187);
										v189 = bic_r(v142, v187);
										v190 = any(&v188);
										if v190 {
											'b49: {
												v194 = lda_u32(add64(a0, splat64(60u64 as u64)), v188);
												v195 = cne_r(v194, splat(0u32 as u32));
												v196 = v195;
												v197 = and_r(v188, v196);
												v198 = any(&v197);
												if v198 {
													v203 = i55d9ff74be4fd881(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v197, a0);
													v205 = bsl_r(v197, ceq_r(v203, splat((-1i64 as i32) as u32)), v195);
													v208 = v205;
													break 'b49;
												} else {
													v208 = v195;
													break 'b49;
												}
											}
											'b56: {
												v209 = v208;
												v210 = and_r(v188, v209);
												v211 = add64(a0, splat64(52u64 as u64));
												v212 = lda_u32(v211, v210);
												v215 = and_r(v208, ceq_r(v212, splat(4294967295u32 as u32)));
												v216 = and_r(v188, v215);
												v217 = any(&v216);
												if v217 {
													v220 = lda_u32(add64(a0, splat64(48u64 as u64)), v216);
													sta_u32(v211, v216, v220);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v224 = add64(a0, splat64(48u64 as u64));
											v225 = lda_u32(v224, v188);
											sta_u32(v224, v188, add_r(v225, splat(1u32 as u32)));
											sta_u32(v33, v188, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v201 = any(&v189);
									if v201 {
										'b59: {
											v230 = v185;
											v231 = and_r(v189, v230);
											v232 = bic_r(v189, v230);
											v233 = any(&v231);
											if v233 {
												'b60: {
													v236 = add64(a0, splat64(60u64 as u64));
													v237 = lda_u32(v236, v231);
													v238 = cne_r(v237, splat(0u32 as u32));
													v239 = v238;
													v240 = and_r(v231, v239);
													v241 = any(&v240);
													if v241 {
														v246 = i55d9ff74be4fd881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, a0);
														v249 = bsl_r(v240, ceq_r(v246, a1), v238);
														v252 = v249;
														break 'b60;
													} else {
														v252 = v238;
														break 'b60;
													}
												}
												sta_u32(v236, v231, and_r(v252, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v244 = any(&v232);
										if v244 {
											'b65: {
												v256 = ceq_r(v34, splat(7u32 as u32));
												v259 = and_r(v256, ceq_r(a1, splat(94u32 as u32)));
												v260 = and_r(v232, v259);
												v261 = bic_r(v232, v259);
												v262 = any(&v260);
												if v262 {
													sta_u32(v33, v260, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v268 = any(&v261);
											if v268 {
												'b70: {
													v271 = orr_r(v256, ceq_r(v34, splat(8u32 as u32)));
													v274 = and_r(v271, ceq_r(a1, splat(93u32 as u32)));
													v275 = and_r(v261, v274);
													v276 = bic_r(v261, v274);
													v277 = any(&v275);
													if v277 {
														sta_u32(v33, v275, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v283 = any(&v276);
												if v283 {
													'b75: {
														v286 = ceq_r(v34, splat(10u32 as u32));
														v287 = and_r(v276, v286);
														v288 = bic_r(v276, v286);
														v289 = any(&v287);
														if v289 {
															v292 = add64(a0, splat64(56u64 as u64));
															v293 = cge_r(a1, splat(48u32 as u32));
															v296 = and_r(and_r(v293, cle_r(a1, splat(57u32 as u32))), splat(1));
															v297 = lda_u32(v292, v287);
															sta_u32(v292, v287, orr_r(v297, v296));
															sta_u32(v33, v287, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v303 = any(&v288);
													if v303 {
														ic67d8caf06278dec(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v288, a0, a1);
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
	} else {
		return ;
	}
}

