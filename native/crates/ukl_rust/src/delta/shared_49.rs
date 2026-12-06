//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `xctx`, called.
pub(super) unsafe fn ib8b5440f4f0ec24d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18944), 288);
	v16 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18952), 288);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18960), 288);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18960)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18964), 288);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18964)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18968), 288);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18968)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18972), 288);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18972)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18976), 288);
	v38 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18976)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18980), 288);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18980)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v58 = fla((cx.fp as u64).wrapping_add(28160), 288);
	cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(18944), &v2, 288);
	return ;
}

/// `ch_counted`, called.
pub(super) unsafe fn ib8bdb1212759e0f7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v43: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v18 = 2784u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v7, false, v16);
					'l9: loop {
						'b13: {
							v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v41, v42, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v41, v42, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v41, v2);
										(v60, v61, v62) = (v111, v42, false);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v41, true, v43);
											break 'b16;
										} else {
											(v60, v61, v62) = (v41, v42, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v60, v61, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v61, v62);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v61, v62);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v61, v62);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v16);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn ib9114bedbceec054(cx: Cx) {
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
	i5031d05905ea5f55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_anti_inner`, called.
pub(super) unsafe fn ib9316d2889547bf6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			ia6d6f08a9ec8bad9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `phase_sketch`, called.
pub(super) unsafe fn ib99739d7266c695d(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<2>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v160: R<4>;
	let mut v164: R<4>;
	let mut v154: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v180: u32;
	let mut v184: R<2>;
	let mut v186: u32;
	let mut v189: i64;
	let mut v192: i32;
	let mut v196: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<2, 4>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 2]))), v36);
				v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 2]));
				v94 = lda_u32(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 2]))), v86);
				v99 = bsl_r(v86, (lo::<2, 4>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words2(v67)[first(&v72) & 7] as u32);
			v110 = (words2(v69)[first(&v72) & 7] as u32);
			iee7ee4e8d2d253e8(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words2(v67)[first(&v127) & 7] as u32);
						v141 = (words2(v69)[first(&v127) & 7] as u32);
						v142 = iceb173cedb6036a2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v127, v31, v139, v140, v141, true);
						v143 = (!v142);
						if v143 {
							i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v127, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v154 = bsl_r(v127, splat(if v143 { u32::MAX } else { 0 }), v70);
					v146 = v154;
					break 'b19;
				} else {
					v146 = v70;
					break 'b19;
				}
			}
			v147 = v146;
			v148 = and_r(v123, v147);
			v149 = any(&v148);
			if v149 {
				i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v148, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((cx.fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			i87ce04c96d8d2b07(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, a0, splat64(a1 as u64));
			v160 = fla((cx.fp as u64).wrapping_add(36864), 248);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(36864), &v6, 248);
			break 'b25;
		} else {
			i714437dedea425f0(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v133, a1);
			v164 = fla((cx.fp as u64).wrapping_add(36864), 248);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(36864), &v6, 248);
			break 'b25;
		}
	}
	'b28: {
		i25453bcc4a63849d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, v132, a3, a4, a5, a6);
		v168 = lda_u32(v32, v6);
		v169 = (words2(v168)[first(&v6) & 7] as u32);
		i32a1a07ade15baa6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, a0, v169, a1, v120, a3, a4, a5, a6);
		v171 = ibffad1b2c12ed92c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v173 = a7.wrapping_add(0u64);
			v174 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, a8, 1u32, v171, 8u32);
			(((v173 as u64)) as *mut u32).write_unaligned((words2(v174)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v180 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v180 == 4294967295u32)) {
		return ;
	} else {
		v184 = ibffad1b2c12ed92c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v6, v31, a1, v180, a4, a5, a6);
		if v124 {
			v186 = v117.wrapping_add(216u32);
			v189 = (((v186 & ((!0u32)))) as i64);
			v192 = (((a1.wrapping_add(((v186 as u64))) as u64)) as *const i32).read_unaligned();
			v196 = (v189.wrapping_add((((v192 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i72eb74a75d520862(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v123, a1, v196.wrapping_add(8u32.wrapping_mul(a3)), splat(v180 as u32), v171, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `state_owner`, called.
pub(super) unsafe fn iba00e1599ebd3936(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn iba399a7bebc7f15b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
			v21 = lo::<2, 4>(shr64(v19, (32u64 as u32) % 64));
			v23 = i7e9df09163458aa0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, (lo::<2, 4>(v19)), 0u32, 1u32, a3);
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v1, v25);
			v28 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, bsl_r(v26, v23, splat(1u32 as u32)));
			v33 = v28;
			break 'b3;
		} else {
			v30 = ia98addaefc84e69f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v31 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v30);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `rl_cell`, called.
pub(super) unsafe fn iba9981ff9f75d6b7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: i64;
	let mut v34: bool;
	let mut v47: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v64: i64;
	'b3: {
		v1 = k;
		v18 = i67798bdb3580b62f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = ic95e62c6666aa99d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = (cx.fp as u64).wrapping_add(7168);
					v30 = v27.wrapping_add((((v26 as u64)).wrapping_mul(8u64)));
					v32 = ic95e62c6666aa99d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, a3, a4, 11u32.wrapping_add(v26));
					(((v30 as u64)) as *mut i64).write_unaligned(v32);
					v34 = any(&v1);
					if v34 {
						v47 = v26.wrapping_add(1u32);
						if v34 {
							if ((v47 < 4u32)) {
								v26 = v47;
								continue 'l4;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = (cx.fp as u64).wrapping_add(8192);
				v44 = i5ea70f481478db99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v42, v27, v43);
				if ((!v44)) {
					v24 = (0i64 as i64);
					break 'b3;
				} else {
					v56 = (((v43 as u64)) as *const u32).read_unaligned();
					v57 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v56);
					v58 = (cx.fp as u64).wrapping_add(8196);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v63 = (((v57.wrapping_add(((v59.wrapping_add(324u32) as u64))) as u64)) as *const u32).read_unaligned();
					v64 = (v63 as i64);
					v24 = v64;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `k0_pass_header_inner`, called.
pub(super) unsafe fn ibaa28057c6fed939(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v41: R<2>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v104: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v155: R<2>;
	let mut v151: u32;
	let mut v153: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v303: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v353: u32;
	let mut v354: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v397: u32;
	let mut v398: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v446: u32;
	let mut v451: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v580: u32;
	let mut v581: u64;
	let mut v582: u32;
	let mut v583: u64;
	let mut v585: u64;
	let mut v589: u32;
	let mut v594: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u32;
	let mut v726: u64;
	let mut v728: u64;
	let mut v732: u32;
	let mut v737: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v866: u32;
	let mut v867: u64;
	let mut v868: u32;
	let mut v869: u64;
	let mut v871: u64;
	let mut v875: u32;
	let mut v880: u64;
	let mut v881: u32;
	let mut v882: u64;
	let mut v885: u32;
	let mut v886: u64;
	let mut v889: u32;
	let mut v890: u64;
	let mut v893: u32;
	let mut v894: u64;
	let mut v897: u32;
	let mut v898: u64;
	let mut v901: u32;
	let mut v902: u64;
	let mut v905: u32;
	let mut v906: u64;
	let mut v909: u32;
	let mut v910: u64;
	let mut v913: u32;
	let mut v914: u64;
	let mut v917: u32;
	let mut v918: u64;
	let mut v921: u32;
	let mut v922: u64;
	let mut v925: u32;
	let mut v926: u64;
	let mut v929: u32;
	let mut v930: u64;
	let mut v933: u32;
	let mut v934: u64;
	let mut v937: u32;
	let mut v938: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v945: u32;
	let mut v946: u64;
	let mut v949: u32;
	let mut v950: u64;
	let mut v953: u32;
	let mut v954: u64;
	let mut v957: u32;
	let mut v958: u64;
	let mut v961: u32;
	let mut v962: u64;
	let mut v965: u32;
	let mut v966: u64;
	let mut v969: u32;
	let mut v970: u64;
	let mut v973: u32;
	let mut v974: u64;
	let mut v977: u32;
	let mut v978: u64;
	let mut v981: u32;
	let mut v982: u64;
	let mut v985: u32;
	let mut v986: u64;
	let mut v989: u32;
	let mut v990: u64;
	let mut v993: u32;
	let mut v994: u64;
	let mut v997: u32;
	let mut v998: u64;
	let mut v1001: u32;
	let mut v1002: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1009: u32;
	let mut v1010: u64;
	let mut v1011: u32;
	let mut v1012: u64;
	let mut v1014: u64;
	let mut v1018: u32;
	let mut v1023: u64;
	let mut v1024: u32;
	let mut v1025: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1152: u32;
	let mut v1153: u64;
	let mut v1154: u32;
	let mut v1155: u64;
	let mut v1157: u64;
	let mut v1161: u32;
	let mut v1166: u64;
	let mut v1167: u32;
	let mut v1168: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1295: u32;
	let mut v1296: u64;
	let mut v1297: u32;
	let mut v1298: u64;
	let mut v1300: u64;
	let mut v1304: u32;
	let mut v1309: u64;
	let mut v1310: u32;
	let mut v1311: u64;
	let mut v1314: u32;
	let mut v1315: u64;
	let mut v1318: u32;
	let mut v1319: u64;
	let mut v1322: u32;
	let mut v1323: u64;
	let mut v1326: u32;
	let mut v1327: u64;
	let mut v1330: u32;
	let mut v1331: u64;
	let mut v1334: u32;
	let mut v1335: u64;
	let mut v1338: u32;
	let mut v1339: u64;
	let mut v1342: u32;
	let mut v1343: u64;
	let mut v1346: u32;
	let mut v1347: u64;
	let mut v1350: u32;
	let mut v1351: u64;
	let mut v1354: u32;
	let mut v1355: u64;
	let mut v1358: u32;
	let mut v1359: u64;
	let mut v1362: u32;
	let mut v1363: u64;
	let mut v1366: u32;
	let mut v1367: u64;
	let mut v1370: u32;
	let mut v1371: u64;
	let mut v1374: u32;
	let mut v1375: u64;
	let mut v1378: u32;
	let mut v1379: u64;
	let mut v1382: u32;
	let mut v1383: u64;
	let mut v1386: u32;
	let mut v1387: u64;
	let mut v1390: u32;
	let mut v1391: u64;
	let mut v1394: u32;
	let mut v1395: u64;
	let mut v1398: u32;
	let mut v1399: u64;
	let mut v1402: u32;
	let mut v1403: u64;
	let mut v1406: u32;
	let mut v1407: u64;
	let mut v1410: u32;
	let mut v1411: u64;
	let mut v1414: u32;
	let mut v1415: u64;
	let mut v1418: u32;
	let mut v1419: u64;
	let mut v1422: u32;
	let mut v1423: u64;
	let mut v1426: u32;
	let mut v1427: u64;
	let mut v1430: u32;
	let mut v1431: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1438: u32;
	let mut v1439: u64;
	let mut v1440: u32;
	let mut v1441: u64;
	let mut v1443: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (cx.fp as u64).wrapping_add(7936);
	v98 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v100 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v104 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v105 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v109 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v95) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v127 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v132 = (((v123.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v133 = cge_r(v127, splat(v132 as u32));
			v134 = v133;
			v135 = bic_r(v41, v134);
			v136 = any(&v135);
			if v136 {
				'b8: {
					v139 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v140 = (v139 != 0u32);
					if v140 {
						v155 = splat(if v140 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v151 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v153 = bsl_r(v135, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v155 = v153;
						break 'b8;
					}
				}
				v156 = bsl_r(v135, v155, v133);
				v143 = v156;
				break 'b7;
			} else {
				v143 = v133;
				break 'b7;
			}
		}
		v144 = v143;
		v145 = and_r(v41, v144);
		v146 = bic_r(v41, v145);
		v147 = any(&v146);
		if v147 {
			'b13: {
				v158 = v116.wrapping_add(16u64);
				v159 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v159.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v165 = v113.wrapping_add(16u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v166);
					(((v167.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v170 = (((v165 as u64)) as *const u32).read_unaligned();
					v171 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v170);
					(((v171.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v165 as u64)) as *const u32).read_unaligned();
					v175 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v174);
					(((v175.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v165 as u64)) as *const u32).read_unaligned();
					v179 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v178);
					(((v179.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v165 as u64)) as *const u32).read_unaligned();
					v183 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v182);
					(((v183.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v165 as u64)) as *const u32).read_unaligned();
					v187 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v186);
					(((v187.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v165 as u64)) as *const u32).read_unaligned();
					v191 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v190);
					(((v191.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v165 as u64)) as *const u32).read_unaligned();
					v195 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v194);
					(((v195.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v165 as u64)) as *const u32).read_unaligned();
					v199 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v198);
					(((v199.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v165 as u64)) as *const u32).read_unaligned();
					v203 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v202);
					(((v203.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v165 as u64)) as *const u32).read_unaligned();
					v207 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v206);
					(((v207.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v165 as u64)) as *const u32).read_unaligned();
					v211 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v210);
					(((v211.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v165 as u64)) as *const u32).read_unaligned();
					v215 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v214);
					(((v215.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v218 = (((v165 as u64)) as *const u32).read_unaligned();
					v219 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v218);
					(((v219.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v165 as u64)) as *const u32).read_unaligned();
					v223 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v222);
					(((v223.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v165 as u64)) as *const u32).read_unaligned();
					v227 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v226);
					(((v227.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v165 as u64)) as *const u32).read_unaligned();
					v231 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v230);
					(((v231.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v165 as u64)) as *const u32).read_unaligned();
					v235 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v234);
					(((v235.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v165 as u64)) as *const u32).read_unaligned();
					v239 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v238);
					(((v239.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v165 as u64)) as *const u32).read_unaligned();
					v243 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v242);
					(((v243.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v165 as u64)) as *const u32).read_unaligned();
					v247 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v246);
					(((v247.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v165 as u64)) as *const u32).read_unaligned();
					v251 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v250);
					(((v251.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v165 as u64)) as *const u32).read_unaligned();
					v255 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v254);
					(((v255.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v165 as u64)) as *const u32).read_unaligned();
					v259 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v258);
					(((v259.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v165 as u64)) as *const u32).read_unaligned();
					v263 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v262);
					(((v263.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v165 as u64)) as *const u32).read_unaligned();
					v267 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v266);
					(((v267.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v165 as u64)) as *const u32).read_unaligned();
					v271 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v270);
					(((v271.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v165 as u64)) as *const u32).read_unaligned();
					v275 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v274);
					(((v275.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v165 as u64)) as *const u32).read_unaligned();
					v279 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v278);
					(((v279.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v165 as u64)) as *const u32).read_unaligned();
					v283 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v282);
					(((v283.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v165 as u64)) as *const u32).read_unaligned();
					v287 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v286);
					(((v287.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v165 as u64)) as *const u32).read_unaligned();
					v291 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v290);
					(((v291.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v294 = (((v165 as u64)) as *const u32).read_unaligned();
					v295 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v294);
					v296 = (((v165 as u64)) as *const u32).read_unaligned();
					v297 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v296);
					v299 = (((v297.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v295, v299);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v303 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v303.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v308 = v113.wrapping_add(20u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					v310 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v309);
					(((v310.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v313 = (((v308 as u64)) as *const u32).read_unaligned();
					v314 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v313);
					(((v314.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v317 = (((v308 as u64)) as *const u32).read_unaligned();
					v318 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v317);
					(((v318.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v321 = (((v308 as u64)) as *const u32).read_unaligned();
					v322 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v321);
					(((v322.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v325 = (((v308 as u64)) as *const u32).read_unaligned();
					v326 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v325);
					(((v326.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v329 = (((v308 as u64)) as *const u32).read_unaligned();
					v330 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v329);
					(((v330.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v333 = (((v308 as u64)) as *const u32).read_unaligned();
					v334 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v333);
					(((v334.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v337 = (((v308 as u64)) as *const u32).read_unaligned();
					v338 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v337);
					(((v338.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v341 = (((v308 as u64)) as *const u32).read_unaligned();
					v342 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v341);
					(((v342.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v345 = (((v308 as u64)) as *const u32).read_unaligned();
					v346 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v345);
					(((v346.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v349 = (((v308 as u64)) as *const u32).read_unaligned();
					v350 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v349);
					(((v350.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v353 = (((v308 as u64)) as *const u32).read_unaligned();
					v354 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v353);
					(((v354.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v357 = (((v308 as u64)) as *const u32).read_unaligned();
					v358 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v357);
					(((v358.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v361 = (((v308 as u64)) as *const u32).read_unaligned();
					v362 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v361);
					(((v362.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v365 = (((v308 as u64)) as *const u32).read_unaligned();
					v366 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v365);
					(((v366.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v369 = (((v308 as u64)) as *const u32).read_unaligned();
					v370 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v369);
					(((v370.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v373 = (((v308 as u64)) as *const u32).read_unaligned();
					v374 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v373);
					(((v374.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v377 = (((v308 as u64)) as *const u32).read_unaligned();
					v378 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v377);
					(((v378.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v381 = (((v308 as u64)) as *const u32).read_unaligned();
					v382 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v381);
					(((v382.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v385 = (((v308 as u64)) as *const u32).read_unaligned();
					v386 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v385);
					(((v386.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v389 = (((v308 as u64)) as *const u32).read_unaligned();
					v390 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v389);
					(((v390.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v393 = (((v308 as u64)) as *const u32).read_unaligned();
					v394 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v393);
					(((v394.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v397 = (((v308 as u64)) as *const u32).read_unaligned();
					v398 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v397);
					(((v398.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v401 = (((v308 as u64)) as *const u32).read_unaligned();
					v402 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v401);
					(((v402.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v405 = (((v308 as u64)) as *const u32).read_unaligned();
					v406 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v405);
					(((v406.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v409 = (((v308 as u64)) as *const u32).read_unaligned();
					v410 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v409);
					(((v410.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v413 = (((v308 as u64)) as *const u32).read_unaligned();
					v414 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v413);
					(((v414.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v417 = (((v308 as u64)) as *const u32).read_unaligned();
					v418 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v417);
					(((v418.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v421 = (((v308 as u64)) as *const u32).read_unaligned();
					v422 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v421);
					(((v422.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v425 = (((v308 as u64)) as *const u32).read_unaligned();
					v426 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v425);
					(((v426.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v429 = (((v308 as u64)) as *const u32).read_unaligned();
					v430 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v429);
					(((v430.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v433 = (((v308 as u64)) as *const u32).read_unaligned();
					v434 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v433);
					(((v434.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v437 = (((v308 as u64)) as *const u32).read_unaligned();
					v438 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v437);
					v439 = (((v308 as u64)) as *const u32).read_unaligned();
					v440 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v438, v442);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v446 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v446.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v451 = v113.wrapping_add(24u64);
					v452 = (((v451 as u64)) as *const u32).read_unaligned();
					v453 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v452);
					(((v453.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v456 = (((v451 as u64)) as *const u32).read_unaligned();
					v457 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v456);
					(((v457.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v460 = (((v451 as u64)) as *const u32).read_unaligned();
					v461 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v460);
					(((v461.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v464 = (((v451 as u64)) as *const u32).read_unaligned();
					v465 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v464);
					(((v465.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v468 = (((v451 as u64)) as *const u32).read_unaligned();
					v469 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v468);
					(((v469.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v472 = (((v451 as u64)) as *const u32).read_unaligned();
					v473 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v472);
					(((v473.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v476 = (((v451 as u64)) as *const u32).read_unaligned();
					v477 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v476);
					(((v477.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v480 = (((v451 as u64)) as *const u32).read_unaligned();
					v481 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v480);
					(((v481.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v484 = (((v451 as u64)) as *const u32).read_unaligned();
					v485 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v484);
					(((v485.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v488 = (((v451 as u64)) as *const u32).read_unaligned();
					v489 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v488);
					(((v489.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v492 = (((v451 as u64)) as *const u32).read_unaligned();
					v493 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v492);
					(((v493.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v496 = (((v451 as u64)) as *const u32).read_unaligned();
					v497 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v496);
					(((v497.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v500 = (((v451 as u64)) as *const u32).read_unaligned();
					v501 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v500);
					(((v501.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v504 = (((v451 as u64)) as *const u32).read_unaligned();
					v505 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v504);
					(((v505.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v508 = (((v451 as u64)) as *const u32).read_unaligned();
					v509 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v508);
					(((v509.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v512 = (((v451 as u64)) as *const u32).read_unaligned();
					v513 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v512);
					(((v513.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v516 = (((v451 as u64)) as *const u32).read_unaligned();
					v517 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v516);
					(((v517.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v520 = (((v451 as u64)) as *const u32).read_unaligned();
					v521 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v520);
					(((v521.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v524 = (((v451 as u64)) as *const u32).read_unaligned();
					v525 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v524);
					(((v525.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v528 = (((v451 as u64)) as *const u32).read_unaligned();
					v529 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v528);
					(((v529.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v532 = (((v451 as u64)) as *const u32).read_unaligned();
					v533 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v532);
					(((v533.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v536 = (((v451 as u64)) as *const u32).read_unaligned();
					v537 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v536);
					(((v537.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v540 = (((v451 as u64)) as *const u32).read_unaligned();
					v541 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v540);
					(((v541.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v544 = (((v451 as u64)) as *const u32).read_unaligned();
					v545 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v544);
					(((v545.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v548 = (((v451 as u64)) as *const u32).read_unaligned();
					v549 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v548);
					(((v549.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v552 = (((v451 as u64)) as *const u32).read_unaligned();
					v553 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v552);
					(((v553.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v556 = (((v451 as u64)) as *const u32).read_unaligned();
					v557 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v556);
					(((v557.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v560 = (((v451 as u64)) as *const u32).read_unaligned();
					v561 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v560);
					(((v561.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v564 = (((v451 as u64)) as *const u32).read_unaligned();
					v565 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v564);
					(((v565.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v568 = (((v451 as u64)) as *const u32).read_unaligned();
					v569 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v568);
					(((v569.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v572 = (((v451 as u64)) as *const u32).read_unaligned();
					v573 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v572);
					(((v573.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v576 = (((v451 as u64)) as *const u32).read_unaligned();
					v577 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v576);
					(((v577.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v580 = (((v451 as u64)) as *const u32).read_unaligned();
					v581 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v580);
					v582 = (((v451 as u64)) as *const u32).read_unaligned();
					v583 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v582);
					v585 = (((v583.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v581, v585);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v589 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v589.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v594 = v113.wrapping_add(28u64);
					v595 = (((v594 as u64)) as *const u32).read_unaligned();
					v596 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v595);
					(((v596.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v599 = (((v594 as u64)) as *const u32).read_unaligned();
					v600 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v599);
					(((v600.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v603 = (((v594 as u64)) as *const u32).read_unaligned();
					v604 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v603);
					(((v604.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v607 = (((v594 as u64)) as *const u32).read_unaligned();
					v608 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v607);
					(((v608.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v611 = (((v594 as u64)) as *const u32).read_unaligned();
					v612 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v611);
					(((v612.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v615 = (((v594 as u64)) as *const u32).read_unaligned();
					v616 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v615);
					(((v616.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v619 = (((v594 as u64)) as *const u32).read_unaligned();
					v620 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v619);
					(((v620.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v623 = (((v594 as u64)) as *const u32).read_unaligned();
					v624 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v623);
					(((v624.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v627 = (((v594 as u64)) as *const u32).read_unaligned();
					v628 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v627);
					(((v628.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v631 = (((v594 as u64)) as *const u32).read_unaligned();
					v632 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v631);
					(((v632.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v635 = (((v594 as u64)) as *const u32).read_unaligned();
					v636 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v635);
					(((v636.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v639 = (((v594 as u64)) as *const u32).read_unaligned();
					v640 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v639);
					(((v640.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v643 = (((v594 as u64)) as *const u32).read_unaligned();
					v644 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v643);
					(((v644.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v647 = (((v594 as u64)) as *const u32).read_unaligned();
					v648 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v647);
					(((v648.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v651 = (((v594 as u64)) as *const u32).read_unaligned();
					v652 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v651);
					(((v652.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v655 = (((v594 as u64)) as *const u32).read_unaligned();
					v656 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v655);
					(((v656.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v659 = (((v594 as u64)) as *const u32).read_unaligned();
					v660 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v659);
					(((v660.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v663 = (((v594 as u64)) as *const u32).read_unaligned();
					v664 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v663);
					(((v664.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v667 = (((v594 as u64)) as *const u32).read_unaligned();
					v668 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v667);
					(((v668.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v671 = (((v594 as u64)) as *const u32).read_unaligned();
					v672 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v671);
					(((v672.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v675 = (((v594 as u64)) as *const u32).read_unaligned();
					v676 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v675);
					(((v676.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v679 = (((v594 as u64)) as *const u32).read_unaligned();
					v680 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v679);
					(((v680.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v683 = (((v594 as u64)) as *const u32).read_unaligned();
					v684 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v683);
					(((v684.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v687 = (((v594 as u64)) as *const u32).read_unaligned();
					v688 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v687);
					(((v688.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v691 = (((v594 as u64)) as *const u32).read_unaligned();
					v692 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v691);
					(((v692.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v695 = (((v594 as u64)) as *const u32).read_unaligned();
					v696 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v695);
					(((v696.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v699 = (((v594 as u64)) as *const u32).read_unaligned();
					v700 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v699);
					(((v700.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v703 = (((v594 as u64)) as *const u32).read_unaligned();
					v704 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v703);
					(((v704.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v707 = (((v594 as u64)) as *const u32).read_unaligned();
					v708 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v707);
					(((v708.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v711 = (((v594 as u64)) as *const u32).read_unaligned();
					v712 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v711);
					(((v712.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v715 = (((v594 as u64)) as *const u32).read_unaligned();
					v716 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v715);
					(((v716.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v719 = (((v594 as u64)) as *const u32).read_unaligned();
					v720 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v719);
					(((v720.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v723 = (((v594 as u64)) as *const u32).read_unaligned();
					v724 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v723);
					v725 = (((v594 as u64)) as *const u32).read_unaligned();
					v726 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v725);
					v728 = (((v726.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v724, v728);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v732 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v732.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v737 = v113.wrapping_add(32u64);
					v738 = (((v737 as u64)) as *const u32).read_unaligned();
					v739 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v738);
					(((v739.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v742 = (((v737 as u64)) as *const u32).read_unaligned();
					v743 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v742);
					(((v743.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v746 = (((v737 as u64)) as *const u32).read_unaligned();
					v747 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v746);
					(((v747.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v750 = (((v737 as u64)) as *const u32).read_unaligned();
					v751 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v750);
					(((v751.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v754 = (((v737 as u64)) as *const u32).read_unaligned();
					v755 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v754);
					(((v755.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v758 = (((v737 as u64)) as *const u32).read_unaligned();
					v759 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v758);
					(((v759.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v762 = (((v737 as u64)) as *const u32).read_unaligned();
					v763 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v762);
					(((v763.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v766 = (((v737 as u64)) as *const u32).read_unaligned();
					v767 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v766);
					(((v767.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v770 = (((v737 as u64)) as *const u32).read_unaligned();
					v771 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v770);
					(((v771.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v774 = (((v737 as u64)) as *const u32).read_unaligned();
					v775 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v774);
					(((v775.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v778 = (((v737 as u64)) as *const u32).read_unaligned();
					v779 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v778);
					(((v779.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v782 = (((v737 as u64)) as *const u32).read_unaligned();
					v783 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v782);
					(((v783.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v786 = (((v737 as u64)) as *const u32).read_unaligned();
					v787 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v786);
					(((v787.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v790 = (((v737 as u64)) as *const u32).read_unaligned();
					v791 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v790);
					(((v791.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v794 = (((v737 as u64)) as *const u32).read_unaligned();
					v795 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v794);
					(((v795.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v798 = (((v737 as u64)) as *const u32).read_unaligned();
					v799 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v798);
					(((v799.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v802 = (((v737 as u64)) as *const u32).read_unaligned();
					v803 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v802);
					(((v803.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v806 = (((v737 as u64)) as *const u32).read_unaligned();
					v807 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v806);
					(((v807.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v810 = (((v737 as u64)) as *const u32).read_unaligned();
					v811 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v810);
					(((v811.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v814 = (((v737 as u64)) as *const u32).read_unaligned();
					v815 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v814);
					(((v815.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v818 = (((v737 as u64)) as *const u32).read_unaligned();
					v819 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v818);
					(((v819.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v822 = (((v737 as u64)) as *const u32).read_unaligned();
					v823 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v822);
					(((v823.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v826 = (((v737 as u64)) as *const u32).read_unaligned();
					v827 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v826);
					(((v827.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v830 = (((v737 as u64)) as *const u32).read_unaligned();
					v831 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v830);
					(((v831.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v834 = (((v737 as u64)) as *const u32).read_unaligned();
					v835 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v834);
					(((v835.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v838 = (((v737 as u64)) as *const u32).read_unaligned();
					v839 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v838);
					(((v839.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v842 = (((v737 as u64)) as *const u32).read_unaligned();
					v843 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v842);
					(((v843.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v846 = (((v737 as u64)) as *const u32).read_unaligned();
					v847 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v846);
					(((v847.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v850 = (((v737 as u64)) as *const u32).read_unaligned();
					v851 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v850);
					(((v851.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v854 = (((v737 as u64)) as *const u32).read_unaligned();
					v855 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v854);
					(((v855.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v858 = (((v737 as u64)) as *const u32).read_unaligned();
					v859 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v858);
					(((v859.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v862 = (((v737 as u64)) as *const u32).read_unaligned();
					v863 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v862);
					(((v863.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v866 = (((v737 as u64)) as *const u32).read_unaligned();
					v867 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v866);
					v868 = (((v737 as u64)) as *const u32).read_unaligned();
					v869 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v868);
					v871 = (((v869.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v867, v871);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v875 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v875.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v880 = v113.wrapping_add(36u64);
					v881 = (((v880 as u64)) as *const u32).read_unaligned();
					v882 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v881);
					(((v882.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v885 = (((v880 as u64)) as *const u32).read_unaligned();
					v886 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v885);
					(((v886.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v889 = (((v880 as u64)) as *const u32).read_unaligned();
					v890 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v889);
					(((v890.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v893 = (((v880 as u64)) as *const u32).read_unaligned();
					v894 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v893);
					(((v894.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v897 = (((v880 as u64)) as *const u32).read_unaligned();
					v898 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v897);
					(((v898.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v901 = (((v880 as u64)) as *const u32).read_unaligned();
					v902 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v901);
					(((v902.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v905 = (((v880 as u64)) as *const u32).read_unaligned();
					v906 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v905);
					(((v906.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v909 = (((v880 as u64)) as *const u32).read_unaligned();
					v910 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v909);
					(((v910.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v913 = (((v880 as u64)) as *const u32).read_unaligned();
					v914 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v913);
					(((v914.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v917 = (((v880 as u64)) as *const u32).read_unaligned();
					v918 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v917);
					(((v918.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v921 = (((v880 as u64)) as *const u32).read_unaligned();
					v922 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v921);
					(((v922.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v925 = (((v880 as u64)) as *const u32).read_unaligned();
					v926 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v925);
					(((v926.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v929 = (((v880 as u64)) as *const u32).read_unaligned();
					v930 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v929);
					(((v930.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v933 = (((v880 as u64)) as *const u32).read_unaligned();
					v934 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v933);
					(((v934.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v937 = (((v880 as u64)) as *const u32).read_unaligned();
					v938 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v937);
					(((v938.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v941 = (((v880 as u64)) as *const u32).read_unaligned();
					v942 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v941);
					(((v942.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v945 = (((v880 as u64)) as *const u32).read_unaligned();
					v946 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v945);
					(((v946.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v949 = (((v880 as u64)) as *const u32).read_unaligned();
					v950 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v949);
					(((v950.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v953 = (((v880 as u64)) as *const u32).read_unaligned();
					v954 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v953);
					(((v954.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v957 = (((v880 as u64)) as *const u32).read_unaligned();
					v958 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v957);
					(((v958.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v961 = (((v880 as u64)) as *const u32).read_unaligned();
					v962 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v961);
					(((v962.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v965 = (((v880 as u64)) as *const u32).read_unaligned();
					v966 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v965);
					(((v966.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v969 = (((v880 as u64)) as *const u32).read_unaligned();
					v970 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v969);
					(((v970.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v973 = (((v880 as u64)) as *const u32).read_unaligned();
					v974 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v973);
					(((v974.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v977 = (((v880 as u64)) as *const u32).read_unaligned();
					v978 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v977);
					(((v978.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v981 = (((v880 as u64)) as *const u32).read_unaligned();
					v982 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v981);
					(((v982.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v985 = (((v880 as u64)) as *const u32).read_unaligned();
					v986 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v985);
					(((v986.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v989 = (((v880 as u64)) as *const u32).read_unaligned();
					v990 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v989);
					(((v990.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v993 = (((v880 as u64)) as *const u32).read_unaligned();
					v994 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v993);
					(((v994.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v997 = (((v880 as u64)) as *const u32).read_unaligned();
					v998 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v997);
					(((v998.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1001 = (((v880 as u64)) as *const u32).read_unaligned();
					v1002 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1001);
					(((v1002.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1005 = (((v880 as u64)) as *const u32).read_unaligned();
					v1006 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1005);
					(((v1006.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1009 = (((v880 as u64)) as *const u32).read_unaligned();
					v1010 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1009);
					v1011 = (((v880 as u64)) as *const u32).read_unaligned();
					v1012 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1011);
					v1014 = (((v1012.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1010, v1014);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1018 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v1018.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1023 = v113.wrapping_add(40u64);
					v1024 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1025 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1024);
					(((v1025.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1028 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1029 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1028);
					(((v1029.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1032 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1033 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1032);
					(((v1033.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1036 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1037 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1036);
					(((v1037.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1040 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1041 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1040);
					(((v1041.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1044 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1045 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1044);
					(((v1045.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1048 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1049 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1048);
					(((v1049.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1052 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1053 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1052);
					(((v1053.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1056 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1057 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1056);
					(((v1057.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1060 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1061 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1060);
					(((v1061.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1064 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1065 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1064);
					(((v1065.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1068 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1069 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1068);
					(((v1069.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1072 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1073 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1072);
					(((v1073.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1076 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1077 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1076);
					(((v1077.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1080 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1081 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1080);
					(((v1081.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1084 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1085 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1084);
					(((v1085.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1088 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1089 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1088);
					(((v1089.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1092 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1093 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1092);
					(((v1093.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1096 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1097 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1096);
					(((v1097.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1100 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1101 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1100);
					(((v1101.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1104 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1105 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1104);
					(((v1105.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1108 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1109 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1108);
					(((v1109.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1112 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1113 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1112);
					(((v1113.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1116 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1117 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1116);
					(((v1117.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1120 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1121 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1120);
					(((v1121.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1124 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1125 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1124);
					(((v1125.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1128 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1129 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1128);
					(((v1129.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1132 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1133 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1132);
					(((v1133.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1136 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1137 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1136);
					(((v1137.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1140 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1141 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1140);
					(((v1141.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1144 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1145 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1144);
					(((v1145.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1148 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1149 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1148);
					(((v1149.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1152 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1153 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1152);
					v1154 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1155 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1154);
					v1157 = (((v1155.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1153, v1157);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1161 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v1161.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1166 = v113.wrapping_add(44u64);
					v1167 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1168 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1167);
					(((v1168.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1171 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1172 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1171);
					(((v1172.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1176 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1175);
					(((v1176.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1180 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1179);
					(((v1180.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1184 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1183);
					(((v1184.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1188 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1187);
					(((v1188.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1192 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1191);
					(((v1192.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1196 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1195);
					(((v1196.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1200 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1199);
					(((v1200.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1204 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1203);
					(((v1204.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1208 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1207);
					(((v1208.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1211 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1212 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1211);
					(((v1212.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1216 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1215);
					(((v1216.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1219 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1220 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1219);
					(((v1220.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1224 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1223);
					(((v1224.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1228 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1227);
					(((v1228.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1232 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1231);
					(((v1232.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1236 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1235);
					(((v1236.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1240 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1239);
					(((v1240.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1244 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1243);
					(((v1244.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1248 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1247);
					(((v1248.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1252 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1251);
					(((v1252.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1256 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1255);
					(((v1256.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1260 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1259);
					(((v1260.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1264 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1263);
					(((v1264.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1268 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1267);
					(((v1268.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1272 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1271);
					(((v1272.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1276 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1275);
					(((v1276.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1280 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1279);
					(((v1280.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1284 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1283);
					(((v1284.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1288 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1287);
					(((v1288.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1291 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1292 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1291);
					(((v1292.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1295 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1296 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1295);
					v1297 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1298 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1297);
					v1300 = (((v1298.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1296, v1300);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1304 = (((v158 as u64)) as *const u32).read_unaligned();
			if ((((v1304.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1309 = v113.wrapping_add(48u64);
				v1310 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1311 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1310);
				(((v1311.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1314 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1315 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1314);
				(((v1315.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1318 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1319 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1318);
				(((v1319.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1322 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1323 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1322);
				(((v1323.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1326 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1327 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1326);
				(((v1327.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1330 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1331 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1330);
				(((v1331.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1334 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1335 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1334);
				(((v1335.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1338 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1339 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1338);
				(((v1339.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1342 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1343 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1342);
				(((v1343.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1346 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1347 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1346);
				(((v1347.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1350 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1351 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1350);
				(((v1351.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1354 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1355 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1354);
				(((v1355.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1358 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1359 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1358);
				(((v1359.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1362 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1363 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1362);
				(((v1363.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1366 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1367 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1366);
				(((v1367.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1370 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1371 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1370);
				(((v1371.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1374 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1375 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1374);
				(((v1375.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1378 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1379 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1378);
				(((v1379.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1382 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1383 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1382);
				(((v1383.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1386 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1387 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1386);
				(((v1387.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1390 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1391 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1390);
				(((v1391.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1394 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1395 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1394);
				(((v1395.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1398 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1399 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1398);
				(((v1399.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1402 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1403 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1402);
				(((v1403.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1406 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1407 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1406);
				(((v1407.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1410 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1411 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1410);
				(((v1411.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1414 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1415 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1414);
				(((v1415.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1418 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1419 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1418);
				(((v1419.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1422 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1423 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1422);
				(((v1423.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1426 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1427 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1426);
				(((v1427.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1430 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1431 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1430);
				(((v1431.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1434 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1435 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1434);
				(((v1435.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1438 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1439 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1438);
				v1440 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1441 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1440);
				v1443 = (((v1441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i0cd2b90c09356527(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1439, v1443);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

