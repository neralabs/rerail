//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i35b1734ceff5e337(cx: Cx) {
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
	iea5c385556ce3d44(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i360062b49a4858fb(cx: &Cx, fp: *mut u8, k: R<2>, a21: u64) {
	let a0: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	v0 = k;
	v44 = (fp as u64).wrapping_add(10752);
	v45 = a21.wrapping_add(v44);
	(((v45.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v45.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v45.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v45.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v45.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v45.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v45.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v45.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v45.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v45.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v45.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v45.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v45.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v45.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v45.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v45.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v45.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v45.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v45.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v45.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v45.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i361062741e75b1c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v28: R<4>;
	let mut v16: R<4>;
	let mut v43: u64;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i8b65cfe230d817dd(cx, fp.wrapping_add(13824), v1, v9, a1, a2);
			v28 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7424), 4);
				v43 = (fp as u64).wrapping_add(7424);
				v17 = fla((fp as u64).wrapping_add(7680), 1);
				v18 = (fp as u64).wrapping_add(7936);
				v19 = (fp as u64).wrapping_add(30208);
				ib0ed004b5ed395a3(cx, fp.wrapping_add(13824), v1, splat64(a0 as u64), a1, v43, v17, v18.wrapping_sub(v19));
				v22 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v23 = v22;
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v30 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v31 = i99e1724416cc1857(cx, fp.wrapping_add(13824), v24, a0, v11, v30, a2);
					v34 = v31;
					break 'b6;
				} else {
					v34 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v35 = any(&v25);
			if v35 {
				v37 = fla((fp as u64).wrapping_add(7936), 80);
				v38 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v39 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(13824), v25, v37, v38, splat(a2 as u32));
				v40 = bsl_w(v25, v39, v34);
				v28 = v40;
				break 'b3;
			} else {
				v28 = v34;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3626746261e79a93(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u64;
	let mut v146: u32;
	let mut v129: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v152: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = (((v54.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v63 = ia215259217eebe44(cx, fp.wrapping_add(20480), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v6, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v52) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v74.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v116 = v71.wrapping_add(8u64);
						v117 = (((v116 as u64)) as *const u32).read_unaligned();
						v118 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v106, v54, v117);
						v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v121 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v106, v54, v120);
						v123 = (((v74.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v126 = v121.wrapping_add(((((v123 as u32)) as u64)));
						if v107 {
							v146 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v146)) {
								v129 = 0u32;
								'l17: loop {
									v132 = (344u32.wrapping_add(4u32.wrapping_mul(v129)) as u64);
									v133 = v118.wrapping_add(v132);
									v135 = (((v126.wrapping_add(v132) as u64)) as *const u32).read_unaligned();
									(((v133 as u64)) as *mut u32).write_unaligned(v135);
									if v107 {
										v152 = v129.wrapping_add(1u32);
										if v107 {
											if ((v152 < v146)) {
												v129 = v152;
												continue 'l17;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v138 = (((v116 as u64)) as *const u32).read_unaligned();
					v139 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v106, v54, v138);
					v140 = (((v116 as u64)) as *const u32).read_unaligned();
					v141 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v106, v62, v140);
					v143 = (((v141.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v106, v139, v143);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `square_map_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3661f3ebf3414e26(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v79: u32;
	let mut v80: bool;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(38400);
	i9c8e94a77e689ade(cx, fp.wrapping_add(21504), v10, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v10) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ia215259217eebe44(cx, fp.wrapping_add(21504), v10, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i6506bd37c82c5674(cx, fp.wrapping_add(21504), v10, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v74 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 != 0u32);
			if v75 {
				v82 = v75;
				break 'b5;
			} else {
				v79 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 0u32);
				v82 = v80;
				break 'b5;
			}
		}
		if v82 {
			return ;
		} else {
			v86 = a27.wrapping_sub(v60).wrapping_mul(8u32);
			v87 = add_r(splat(v86 as u32), a28);
			v92 = (((v71.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v87, splat(v92 as u32));
			v95 = and_r(v10, v94);
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v101 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v96, v49, v100);
				v103 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v104 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v96, v49, v103);
				v106 = (((v101.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v107 = v104.wrapping_add(320u64);
				(((v107 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v106)));
				(((v104.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v106);
				v113 = v101.wrapping_add(336u64);
				v115 = mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v117 = ld_u64((0u64.wrapping_add((v113 as u64))) as *const u8, ix_on(v96, v87), 8);
				v118 = v104.wrapping_add(336u64);
				v119 = add64(splat64(v118 as u64), v115);
				{ let i = words2(v87); stj_u64(v96, mul64(mul64(v117, v117), v117), |j| ((0u64.wrapping_add((v118 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_reads_from`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i36c279f0dc7aa54a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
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

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i370b360dd07616d7(cx: Cx) {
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
	i225374fb269252f6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3736870b50af1a55(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = ia1f11303be47b627(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3763221960a49909(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `k0_agg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i377b2b4068e6d662(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: i64;
	let mut v102: i64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: i64;
	let mut v109: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: i64;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v222: R<4>;
	let mut v261: u64;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v258: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	'b3: {
		v1 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v35 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v1, a0, a4, 34u32);
		v36 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v1, a0, a4, 36u32);
		v37 = cne_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = ica2b692c3d245730(cx, fp.wrapping_add(6656), v39, a0, v36);
			v45 = bsl_r(v39, ceq_r(and_r(v42, splat(65535u32 as u32)), splat(35u32 as u32)), v37);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v37;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = bic_r(v1, v49);
		v51 = bsl_r(v50, v35, v36);
		v52 = bsl_r(v50, v36, v35);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			(((a5 as u64)) as *mut u32).write_unaligned((words2(a4)[last(&v55)] as u32));
			(v61, v62) = (v55, 12u32);
			break 'b6;
		} else {
			(v61, v62) = (v11, v13);
			break 'b6;
		}
	}
	'b11: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b12: {
				v66 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v63, a0, v51, 41u32);
				v67 = cne_r(v66, splat(4294967295u32 as u32));
				v68 = v67;
				v69 = bic_r(v63, v68);
				v70 = any(&v69);
				if v70 {
					v75 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v69, a0, v51, 42u32);
					v77 = bsl_r(v69, cne_r(v75, splat(4294967295u32 as u32)), v67);
					v80 = v77;
					break 'b12;
				} else {
					v80 = v67;
					break 'b12;
				}
			}
			'b15: {
				v81 = v80;
				v82 = and_r(v63, v81);
				v83 = any(&v82);
				if v83 {
					(((a5 as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v82)] as u32));
					v86 = bsl_r(v82, splat(21u32 as u32), splat(v62 as u32));
					v87 = orr_r(v61, v82);
					(v90, v91) = (v87, v86);
					break 'b15;
				} else {
					(v90, v91) = (v61, splat(v62 as u32));
					break 'b15;
				}
			}
			v92 = bic_r(v63, v90);
			v93 = any(&v92);
			if v93 {
				'b20: {
					v95 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v92, a0, v51, 35u32);
					v96 = a0.wrapping_add(184u64);
					v97 = (((v96 as u64)) as *const i64).read_unaligned();
					v98 = cat_w(a2, R([vdupq_n_u32(0); 2]));
					v99 = sx64(a3);
					v100 = ((-1i64 as i32) as i64);
					v102 = (((a0.wrapping_add(256u64) as u64)) as *const i64).read_unaligned();
					v104 = ceq_r(v95, splat(4294967295u32 as u32));
					v105 = and_r(v92, v104);
					v106 = bic_r(v92, v104);
					v108 = (((base_on(&v105, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
					v109 = any(&v106);
					if v109 {
						v112 = i078397e47a53f448(cx, fp.wrapping_add(5632), v106, a0, v95);
						v113 = bsl_w(v106, v112, splat64(v108 as u64));
						v116 = v113;
						break 'b20;
					} else {
						v116 = splat64(v108 as u64);
						break 'b20;
					}
				}
				'b23: {
					i24605fd51cb7f234(cx, fp.wrapping_add(5632), v92, a1, 1u32, splat64(v97 as u64), v98, v99, splat64(v100 as u64), splat64(v102 as u64), v116);
					v118 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v92, a0, v51, 11u32);
					v120 = cne_r(v118, splat(4294967295u32 as u32));
					v121 = and_r(v92, v120);
					v122 = any(&v121);
					if v122 {
						v124 = (((v96 as u64)) as *const i64).read_unaligned();
						i24605fd51cb7f234(cx, fp.wrapping_add(5632), v121, a1, 2u32, splat64(v124 as u64), v98, v99, splat64(v100 as u64), splat64((0i64 as i64) as u64), cat_w(v118, R([vdupq_n_u32(0); 2])));
						v127 = if5fec0920a881760(cx, fp.wrapping_add(5632), v121, a0, a1, v118, a5);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v121, v129);
						v131 = bsl_r(v130, v127, v91);
						v132 = orr_r(v90, v130);
						(v135, v136) = (v132, v131);
						break 'b23;
					} else {
						(v135, v136) = (v90, v91);
						break 'b23;
					}
				}
				v137 = bic_r(v92, v135);
				v138 = any(&v137);
				if v138 {
					v140 = (((v96 as u64)) as *const i64).read_unaligned();
					i24605fd51cb7f234(cx, fp.wrapping_add(5632), v137, a1, 2u32, splat64(v140 as u64), v98, v99, splat64(v100 as u64), splat64(v100 as u64), cat_w(v52, R([vdupq_n_u32(0); 2])));
					v143 = if5fec0920a881760(cx, fp.wrapping_add(5632), v137, a0, a1, v52, a5);
					v145 = cne_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bsl_r(v146, v143, v136);
					v148 = orr_r(v135, v146);
					v149 = bic_r(v137, v148);
					v150 = any(&v149);
					if v150 {
						'b30: {
							v153 = i08fdd13c864a36a7(cx, fp.wrapping_add(5632), v149, a0, v51, 27u32);
							v155 = ceq_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v149, v155);
							v157 = any(&v156);
							if v157 {
								(((a5 as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v156)] as u32));
								v161 = bsl_r(v156, splat(22u32 as u32), v147);
								v162 = orr_r(v148, v156);
								(v165, v166) = (v162, v161);
								break 'b30;
							} else {
								(v165, v166) = (v148, v147);
								break 'b30;
							}
						}
						v167 = bic_r(v149, v165);
						v168 = any(&v167);
						if v168 {
							'b35: {
								v170 = ica2b692c3d245730(cx, fp.wrapping_add(6656), v167, a0, v153);
								v173 = cne_r(and_r(v170, splat(65535u32 as u32)), splat(23u32 as u32));
								v174 = and_r(v167, v173);
								v175 = any(&v174);
								if v175 {
									(((a5 as u64)) as *mut u32).write_unaligned((words2(v153)[last(&v174)] as u32));
									v179 = bsl_r(v174, splat(8u32 as u32), v166);
									v180 = orr_r(v165, v174);
									(v183, v184) = (v180, v179);
									break 'b35;
								} else {
									(v183, v184) = (v165, v166);
									break 'b35;
								}
							}
							v185 = bic_r(v167, v183);
							v186 = any(&v185);
							if v186 {
								v188 = a0.wrapping_add(8u64);
								v189 = (((v188 as u64)) as *const u64).read_unaligned();
								v190 = a0.wrapping_add(40u64);
								v191 = (((v188 as u64)) as *const u64).read_unaligned();
								v192 = i80016630e87012a0(cx, fp.wrapping_add(6656), v185, v189, v190, v191, v153);
								(v195, v196, v197, v198, v199) = (v185, v192, v183, splat((0i64 as i32) as u32), v184);
								'l38: loop {
									'b43: {
										v200 = any(&v195);
										if v200 {
											v208 = cne_r(v196, splat(4294967295u32 as u32));
											v209 = and_r(v195, v208);
											v210 = any(&v209);
											if v210 {
												'b48: {
													v213 = i5c3e171c94664ca5(cx, fp.wrapping_add(5632), v209, a0, v196);
													v215 = ceq_r(v213, R([vdupq_n_u32(0); 2]));
													v216 = and_r(v209, v215);
													v217 = bic_r(v209, v216);
													v218 = bic_r(v217, v197);
													v219 = any(&v218);
													if v219 {
														v222 = fla((fp as u64).wrapping_add(4352), 4);
														v261 = (fp as u64).wrapping_add(4352);
														v223 = i6a27a623751ff6c0(cx, fp.wrapping_add(5632), v218, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v198, v196, v261, splat64(a5 as u64));
														v225 = cne_r(v223, splat(4294967295u32 as u32));
														v226 = and_r(v218, v225);
														v227 = bsl_r(v226, v223, v199);
														v228 = orr_r(v197, v226);
														v229 = bic_r(v218, v228);
														v230 = any(&v229);
														if v230 {
															'b53: {
																v239 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v241 = cne_r(v239, splat(4294967295u32 as u32));
																v242 = and_r(v229, v241);
																v243 = any(&v242);
																if v243 {
																	(((a5 as u64)) as *mut u32).write_unaligned((words2(v196)[last(&v242)] as u32));
																	v247 = bsl_r(v242, splat(19u32 as u32), v227);
																	v248 = orr_r(v228, v242);
																	(v251, v252) = (v248, v247);
																	break 'b53;
																} else {
																	(v251, v252) = (v228, v227);
																	break 'b53;
																}
															}
															v253 = bic_r(v229, v216);
															v254 = bic_r(v253, v251);
															v256 = bsl_r(v254, add_r(v198, splat((1i64 as i32) as u32)), v198);
															(v233, v234, v235) = (v251, v256, v252);
															break 'b48;
														} else {
															(v233, v234, v235) = (v228, v198, v227);
															break 'b48;
														}
													} else {
														(v233, v234, v235) = (v197, v198, v199);
														break 'b48;
													}
												}
												v236 = bic_r(v209, v233);
												v237 = any(&v236);
												if v237 {
													v258 = i3c1f9146381a6ed2(cx, fp.wrapping_add(5632), v236, a0, v153, v196);
													(v195, v196, v197, v198, v199) = (v236, v258, v233, v234, v235);
													continue 'l38;
												} else {
													(v202, v203) = (v233, v235);
													break 'b43;
												}
											} else {
												(v202, v203) = (v197, v199);
												break 'b43;
											}
										} else {
											(v202, v203) = (v197, v199);
											break 'b43;
										}
									}
									v204 = bic_r(v185, v202);
									v205 = bsl_r(v204, splat(4294967295u32 as u32), v203);
									v73 = v205;
									break 'b11;
								}
							} else {
								v73 = v184;
								break 'b11;
							}
						} else {
							v73 = v166;
							break 'b11;
						}
					} else {
						v73 = v147;
						break 'b11;
					}
				} else {
					v73 = v136;
					break 'b11;
				}
			} else {
				v73 = v91;
				break 'b11;
			}
		} else {
			v73 = splat(v62 as u32);
			break 'b11;
		}
	}
	return v73;
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3781a9c4516f6cdc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v110: u32;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v98: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v121: u32;
	v1 = k;
	v11 = and_r(a1, splat(7));
	v12 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v13 = a2.checked_div(8u32).unwrap_or(0);
	if ((v13 <= 1u32)) {
		v16 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = i58f93933e310b567(cx, fp.wrapping_add(6144), v1, a0, v11);
		v19 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v18.0[1]); vst1q_u32(_ka.as_mut_ptr(), v1.0[1]); splat(if _ka[3] != 0 { _a[3] } else { 0 }) };
		{ let v = v19; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v21 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v18, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(1796), 8);
		v25 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		stj_u32(v1, v25, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v31 = fla((fp as u64).wrapping_add(2048), 4);
			v32 = i58f93933e310b567(cx, fp.wrapping_add(4608), v1, a0, v11);
			{ let v = v32; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v35 = ceq_r(v11, splat(7u32 as u32));
			v36 = and_r(v1, v35);
			v37 = any(&v36);
			if v37 {
				v41 = add64(splat64(a3 as u64), mul64(cat_w(v12, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v42, v12, v36); for r in 0..2 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v13 <= 8u32)) {
				v50 = clt_r(v11, splat(v13 as u32));
				v51 = and_r(v1, v50);
				v52 = bic_r(v1, v50);
				v56 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v11.0[r], v51.0[r]); r += 1; } R(_o) };
				v57 = bsl_r(v52, splat(0u32 as u32), v56);
				v58 = i58f93933e310b567(cx, fp.wrapping_add(4608), v1, v57, v11);
				v59 = fla((fp as u64).wrapping_add(1792), 8);
				v60 = sub_r(v58, v57);
				v62 = { let v = words2(v60); let l = words2(and_r(v12, splat(7u32 as u32))); let b = bits(&v1); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
				v63 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				stj_u32(v1, sub_r(add_r(v62, v63), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v67 = fla((fp as u64).wrapping_add(1796), 8);
				v68 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v58.0[1]); vst1q_u32(_ka.as_mut_ptr(), v1.0[1]); splat(if _ka[3] != 0 { _a[3] } else { 0 }) };
				stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v72 = ceq_r(a1, splat(0u32 as u32));
					v73 = and_r(v1, v72);
					v74 = any(&v73);
					if v74 {
						'b16: {
							if v74 {
								if ((0u32 < v13)) {
									(v101, v102) = (0u32, 0u32);
									'l17: loop {
										v105 = a3.wrapping_add((((v101 as u64)).wrapping_mul(4u64)));
										v106 = (((v105 as u64)) as *const u32).read_unaligned();
										(((v105 as u64)) as *mut u32).write_unaligned(v102);
										v108 = v102.wrapping_add(v106);
										if v74 {
											v121 = v101.wrapping_add(1u32);
											if v74 {
												if ((v121 < v13)) {
													(v101, v102) = (v121, v108);
													continue 'l17;
												} else {
													v110 = v108;
													break 'b16;
												}
											} else {
												v110 = v108;
												break 'b16;
											}
										} else {
											v110 = v108;
											break 'b16;
										}
									}
								} else {
									v110 = 0u32;
									break 'b16;
								}
							} else {
								v110 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v110);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v85 = fla((fp as u64).wrapping_add(1792), 8);
				v89 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v12.0[r], v1.0[r]); r += 1; } R(_o) };
				v90 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				stj_u32(v1, sub_r(add_r(v89, v90), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v94 = fla((fp as u64).wrapping_add(1796), 8);
				v98 = (((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v98 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v77 = fla((fp as u64).wrapping_add(1792), 8);
		v78 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `probe_order`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i37829b0b35cbe62d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v7: R<2>;
	let mut v13: R<2>;
	let mut v28: u64;
	let mut v29: i64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v47: i64;
	let mut v50: i32;
	let mut v60: i64;
	let mut v63: i32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: u32;
	let mut v72: u32;
	let mut v92: i64;
	let mut v93: i64;
	let mut v94: bool;
	let mut v97: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v82: u32;
	let mut v86: u32;
	let mut v177: u32;
	let mut v318: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v101: bool;
	let mut v128: i64;
	let mut v129: i64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v184: u64;
	let mut v185: u32;
	let mut v192: u64;
	let mut v328: R<2>;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v343: bool;
	let mut v108: i64;
	let mut v109: i64;
	let mut v110: bool;
	let mut v113: bool;
	let mut v186: i64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v195: i64;
	let mut v198: i32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v117: u32;
	let mut v121: u32;
	let mut v209: u32;
	let mut v217: R<2>;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v228: R<2>;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v118: u32;
	let mut v119: bool;
	let mut v224: u8;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v137: bool;
	let mut v153: u32;
	let mut v156: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v261: R<2>;
	let mut v369: R<2>;
	let mut v144: i64;
	let mut v145: i64;
	let mut v146: bool;
	let mut v149: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v269: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v249: u32;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v287: R<2>;
	let mut v292: bool;
	let mut v170: u32;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	'b5: {
		v7 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (a1 as i64);
		v33 = (v29.wrapping_sub(((v28 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v34 = v33.wrapping_add(40u32);
		v38 = (((v28.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v33.wrapping_add(56u32);
		v43 = (((v28.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = a0.wrapping_add(340u64);
		v47 = (((v34 & ((!3u32)))) as i64);
		v50 = (((v28.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
		(((v44 as u64)) as *mut u32).write_unaligned(((v47.wrapping_add((((v50 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v43 != 0u32)) {
			'b6: {
				v60 = (((v39 & ((!7u32)))) as i64);
				v63 = (((v28.wrapping_add(((v39 as u64))) as u64)) as *const i32).read_unaligned();
				v67 = (v60.wrapping_add((((v63 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v68 = (0u32 < v43);
				if v68 {
					v92 = (((v28.wrapping_add(((v67.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v93 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v7, a0, 0u32);
					v94 = (v92 < v93);
					v97 = v94;
					break 'b6;
				} else {
					v97 = v68;
					break 'b6;
				}
			}
			'b15: {
				if v97 {
					v82 = 0u32;
					'l14: loop {
						v83 = v82.wrapping_add(1u32);
						v84 = any(&v7);
						if v84 {
							'b36: {
								v101 = (v83 < v43);
								if v101 {
									v108 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v83)) as u64))) as u64)) as *const i64).read_unaligned();
									v109 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v7, a0, 0u32);
									v110 = (v108 < v109);
									v113 = v110;
									break 'b36;
								} else {
									v113 = v101;
									break 'b36;
								}
							}
							if v113 {
								v82 = v83;
								continue 'l14;
							} else {
								v86 = v83;
								break 'b15;
							}
						} else {
							v86 = v83;
							break 'b15;
						}
					}
				} else {
					v86 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v87 = (v86 < v43);
				if v87 {
					v128 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v86)) as u64))) as u64)) as *const i64).read_unaligned();
					v129 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v7, a0, 0u32);
					v130 = (v128 == v129);
					v133 = v130;
					break 'b31;
				} else {
					v133 = v87;
					break 'b31;
				}
			}
			'b49: {
				if v133 {
					v117 = v86;
					'l48: loop {
						v118 = v117.wrapping_add(1u32);
						v119 = any(&v7);
						if v119 {
							'b73: {
								v137 = (v118 < v43);
								if v137 {
									v144 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v118)) as u64))) as u64)) as *const i64).read_unaligned();
									v145 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v7, a0, 0u32);
									v146 = (v144 == v145);
									v149 = v146;
									break 'b73;
								} else {
									v149 = v137;
									break 'b73;
								}
							}
							if v149 {
								v117 = v118;
								continue 'l48;
							} else {
								v121 = v118;
								break 'b49;
							}
						} else {
							v121 = v118;
							break 'b49;
						}
					}
				} else {
					v121 = v86;
					break 'b49;
				}
			}
			'b69: {
				if ((v86 > 0u32)) {
					v153 = v86.wrapping_sub(1u32);
					v156 = v153;
					break 'b69;
				} else {
					v156 = 0u32;
					break 'b69;
				}
			}
			'b82: {
				v158 = ((v156 as u64)).wrapping_mul(64u64);
				v160 = ((v121 as u64)).wrapping_mul(64u64);
				v161 = (v38 as u64);
				if ((v158 < v161)) {
					v164 = (v158 as u32);
					v167 = v164;
					break 'b82;
				} else {
					v167 = v38;
					break 'b82;
				}
			}
			if ((v160 < v161)) {
				v170 = (v160 as u32);
				(v71, v72) = (v170, v167);
				break 'b5;
			} else {
				(v71, v72) = (v38, v167);
				break 'b5;
			}
		} else {
			(v71, v72) = (v38, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v33.wrapping_add(72u32);
		v79 = (((v28.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			if ((v71 <= v79)) {
				v177 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				if ((v177 >= v74)) {
					'b33: {
						if ((0u32 < v74)) {
							(v184, v185) = (2685821657736338717u64, 0u32);
							'l32: loop {
								v186 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v7, a0, v185);
								v189 = ((v184 ^ ((v186 as u64)))).wrapping_mul(15485907386658061715u64);
								v190 = any(&v7);
								if v190 {
									v209 = v185.wrapping_add(1u32);
									if v190 {
										if ((v209 < v74)) {
											(v184, v185) = (v189, v209);
											continue 'l32;
										} else {
											v192 = v189;
											break 'b33;
										}
									} else {
										v192 = v189;
										break 'b33;
									}
								} else {
									v192 = v189;
									break 'b33;
								}
							}
						} else {
							v192 = 2685821657736338717u64;
							break 'b33;
						}
					}
					'b53: {
						v195 = (((v75 & ((!0u32)))) as i64);
						v198 = (((v28.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
						v202 = (v195.wrapping_add((((v198 as i64)).wrapping_mul((1i64 as i64)))) as u32);
						v204 = (v192.wrapping_shr(56u64 as u32) as u32);
						if ((v72 < v71)) {
							(v217, v218, v219, v220) = (v7, v72, splat(v71 as u32), v13);
							'l52: loop {
								'b70: {
									v224 = (((base_on(&v217, (v28.wrapping_add(((v202.wrapping_add(v218) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
									v226 = (((v224 as u32)) == v204);
									if v226 {
										v236 = if76e00b3fb1e73fa(cx, fp.wrapping_add(4608), v217, a0, v218, v74);
										v238 = bsl_r(v217, ceq_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
										v241 = v238;
										break 'b70;
									} else {
										v241 = splat(if v226 { u32::MAX } else { 0 });
										break 'b70;
									}
								}
								v242 = v241;
								v243 = and_r(v217, v242);
								v244 = bsl_r(v243, splat(v218 as u32), v219);
								v245 = orr_r(v220, v243);
								v246 = bic_r(v217, v245);
								v247 = any(&v246);
								if v247 {
									v249 = v218.wrapping_add(1u32);
									if v247 {
										if ((v249 < v71)) {
											(v217, v218, v219, v220) = (v246, v249, v244, v245);
											continue 'l52;
										} else {
											v228 = v244;
											break 'b53;
										}
									} else {
										v228 = v244;
										break 'b53;
									}
								} else {
									v228 = v244;
									break 'b53;
								}
							}
						} else {
							v228 = splat(v71 as u32);
							break 'b53;
						}
					}
					'b72: {
						v230 = clt_r(v228, splat(v71 as u32));
						v231 = and_r(v7, v230);
						v232 = any(&v231);
						if v232 {
							v257 = add_r(v228, splat(1u32 as u32));
							v258 = bsl_r(v231, v257, v228);
							(v267, v268) = (v231, v258);
							'l71: loop {
								'b87: {
									v269 = any(&v267);
									if v269 {
										v271 = clt_r(v268, splat(v71 as u32));
										v272 = v271;
										v273 = and_r(v267, v272);
										v274 = add_r(splat(v202 as u32), v268);
										v277 = ld_u8(base_on(&v273, 0u64.wrapping_add((v28 as u64))), ix_on(v273, v274), 1);
										v281 = and_r(v271, ceq_r(v277, splat(v204 as u32)));
										v282 = and_r(v267, v281);
										v283 = any(&v282);
										if v283 {
											v287 = bsl_r(v282, add_r(v268, splat(1u32 as u32)), v268);
											(v267, v268) = (v282, v287);
											continue 'l71;
										} else {
											(v290, v291) = (v231, v268);
											break 'b87;
										}
									} else {
										(v290, v291) = (v231, v268);
										break 'b87;
									}
								}
								'l87: loop {
									v292 = any(&v290);
									if v292 {
										'b96: {
											v294 = cgt_r(v291, v257);
											v295 = v294;
											v296 = and_r(v290, v295);
											v297 = any(&v296);
											if v297 {
												v301 = i6991dfcbcd4d1bc7(cx, fp.wrapping_add(4608), v296, a0, sub_r(v291, splat(1u32 as u32)), v74);
												v303 = bsl_r(v296, cne_r(v301, splat((0i64 as i32) as u32)), v294);
												v306 = v303;
												break 'b96;
											} else {
												v306 = v294;
												break 'b96;
											}
										}
										v307 = v306;
										v308 = and_r(v290, v307);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, sub_r(v291, splat(1u32 as u32)), v291);
											(v290, v291) = (v308, v312);
											continue 'l87;
										} else {
											v261 = v291;
											break 'b72;
										}
									} else {
										v261 = v291;
										break 'b72;
									}
								}
							}
						} else {
							v261 = v228;
							break 'b72;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v7)] as u32));
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v7)] as u32));
					return ;
				} else {
					(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
					break 'b13;
				}
			} else {
				(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
				break 'b13;
			}
		} else {
			(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v318 = any(&v315);
			if v318 {
				v321 = clt_r(v316, v317);
				v322 = and_r(v315, v321);
				v323 = any(&v322);
				if v323 {
					v328 = add_r(v316, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v317, v316).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v330 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
					v331 = i98c32b870907640d(cx, fp.wrapping_add(4608), v322, a0, v328, splat(v330 as u32));
					v333 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v331.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v334 = and_r(v322, v333);
					v335 = bic_r(v322, v333);
					v337 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v316);
					v338 = bsl_r(v335, v328, v317);
					(v315, v316, v317) = (v322, v337, v338);
					continue 'l13;
				} else {
					(v341, v342) = (v7, v316);
					break 'b28;
				}
			} else {
				(v341, v342) = (v7, v316);
				break 'b28;
			}
		}
		'l28: loop {
			'b45: {
				v343 = any(&v341);
				if v343 {
					'b54: {
						v350 = clt_r(v342, splat(v38 as u32));
						v351 = v350;
						v352 = and_r(v341, v351);
						v353 = any(&v352);
						if v353 {
							v357 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v358 = i6991dfcbcd4d1bc7(cx, fp.wrapping_add(4608), v352, a0, v342, v357);
							v360 = bsl_r(v352, ceq_r(v358, splat((0i64 as i32) as u32)), v350);
							v363 = v360;
							break 'b54;
						} else {
							v363 = v350;
							break 'b54;
						}
					}
					v364 = v363;
					v365 = and_r(v341, v364);
					v366 = any(&v365);
					if v366 {
						v369 = bsl_r(v365, add_r(v342, splat(1u32 as u32)), v342);
						(v341, v342) = (v365, v369);
						continue 'l28;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v316)[last(&v7)] as u32));
			(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v342)[last(&v7)] as u32));
			return ;
		}
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i37a897019d7a5c15(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = ide4a2a827b89c381(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i99e1724416cc1857(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = i22e3f1dab6bcb690(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 2]))))), v61);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i99e1724416cc1857(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											i37ed6d8d5388bbf7(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v108 as u64), mul64(splat64(4u64 as u64), cat_w(a7, R([vdupq_n_u32(0); 2]))))), v47, splat((-1i64 as i32) as u32));
							icd7a48e5de1163a2(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `chains_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i37ae3ccd2c9576d7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: u32;
	v8 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v8, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v8) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = ia215259217eebe44(cx, fp.wrapping_add(38912), v8, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v8, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v8, v105);
			v107 = bic_r(v8, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(53760);
					i53fa0114472c34ed(cx, fp.wrapping_add(38912), v107, v57, v75, v110.wrapping_sub(v111));
					v114 = fla((fp as u64).wrapping_add(19968), 216);
					v115 = (l64(v114)[first(&v107) & 7] as u64);
					core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					v118 = (((v72.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v119 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v107, v57, v118);
					v121 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v98));
					v124 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v107, v121), 1);
					v125 = add_r(v121, splat(4u32 as u32));
					v128 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v107, v125), 1);
					v130 = (((v119.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v131 = cgt_r(v128, splat(0u32 as u32));
					v132 = v131;
					v133 = and_r(v107, v132);
					v134 = any(&v133);
					if v134 {
						v137 = i4f934311a4eb5fd3(cx, fp.wrapping_add(38912), v133, v110, v98);
						v139 = bsl_r(v133, cne_r(v137, splat(4294967295u32 as u32)), v131);
						v142 = v139;
						break 'b12;
					} else {
						v142 = v131;
						break 'b12;
					}
				}
				'b15: {
					v143 = v142;
					v144 = and_r(v107, v143);
					v145 = any(&v144);
					if v145 {
						v148 = (((v119.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						v149 = v148.wrapping_add(7u32);
						v151 = (v149 & ((!7u32)));
						v154 = bsl_r(v144, add_r(splat(v151 as u32), mul_r(splat(2776u32 as u32), v98)), splat(4294967295u32 as u32));
						v157 = v154;
						break 'b15;
					} else {
						v157 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				(v159, v160, v161, v162, v163, v164) = (v107, 0u32, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(4294967295u32 as u32), v106);
				'l16: loop {
					v165 = any(&v159);
					if v165 {
						v168 = clt_r(splat(v160 as u32), v128);
						v169 = and_r(v159, v168);
						v170 = any(&v169);
						if v170 {
							'b25: {
								v174 = cne_r(v157, splat(4294967295u32 as u32));
								v175 = and_r(v169, v174);
								v176 = any(&v175);
								if v176 {
									v179 = fla((fp as u64).wrapping_add(36352), 56);
									v180 = i6ffe991b55e02e02(cx, fp.wrapping_add(38912), v175, splat64(v110 as u64), splat64(v119 as u64), v98, splat(v160 as u32), v179);
									v181 = v180;
									v182 = and_r(v175, v181);
									v183 = fla((fp as u64).wrapping_add(36380), 56);
									v184 = ld_u32(((fp as u64).wrapping_add(36380)) as *const u8, iota(0), 56);
									v185 = cne_r(v184, v161);
									v186 = v185;
									v187 = bic_r(v182, v186);
									v188 = fla((fp as u64).wrapping_add(36384), 56);
									v189 = ld_u32(((fp as u64).wrapping_add(36384)) as *const u8, iota(0), 56);
									v191 = orr_r(v185, cne_r(v189, v162));
									v192 = v191;
									v193 = bic_r(v182, v192);
									v194 = fla((fp as u64).wrapping_add(36404), 56);
									v195 = ld_u32(((fp as u64).wrapping_add(36404)) as *const u8, iota(0), 56);
									v199 = and_r(v180, orr_r(v191, cne_r(v195, v163)));
									v200 = and_r(v175, v199);
									v201 = any(&v200);
									if v201 {
										v219 = i56f24d43d7923399(cx, fp.wrapping_add(38912), v200, splat64(v110 as u64), splat64(v119 as u64), v179, splat64(v119 as u64), v157);
										v220 = ld_u32(((fp as u64).wrapping_add(36380)) as *const u8, iota(0), 56);
										v221 = bsl_r(v200, v220, v161);
										v222 = ld_u32(((fp as u64).wrapping_add(36384)) as *const u8, iota(0), 56);
										v223 = bsl_r(v200, v222, v162);
										v224 = ld_u32(((fp as u64).wrapping_add(36404)) as *const u8, iota(0), 56);
										v225 = bsl_r(v200, v224, v163);
										(v204, v205, v206) = (v221, v223, v225);
										break 'b25;
									} else {
										(v204, v205, v206) = (v161, v162, v163);
										break 'b25;
									}
								} else {
									(v204, v205, v206) = (v161, v162, v163);
									break 'b25;
								}
							}
							'b28: {
								v209 = add_r(splat(v130 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(v160 as u32))));
								v212 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v169, v209), 1);
								v213 = iff3f8119296c11a1(cx, fp.wrapping_add(38912), v169, v110, v119, v98, v160, v212, v119, 0u32, v157, false);
								v215 = cne_r(v213, splat(0u32 as u32));
								v216 = and_r(v169, v215);
								v217 = any(&v216);
								if v217 {
									v228 = add_r(v121, splat(12u32 as u32));
									{ let i = words2(v228); stj_u32(v216, v213, |j| ((0u64.wrapping_add((v119 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v232 = orr_r(v164, v216);
									v235 = v232;
									break 'b28;
								} else {
									v235 = v164;
									break 'b28;
								}
							}
							v236 = bic_r(v169, v235);
							v237 = any(&v236);
							if v237 {
								v239 = v160.wrapping_add(1u32);
								(v159, v160, v161, v162, v163, v164) = (v236, v239, v204, v205, v206, v235);
								continue 'l16;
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

/// `enc_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i37c9d8ae7e327d2f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v34: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v72: u32;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v2, v18);
			v20 = bic_r(v2, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31) = (v20, 0u32, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v32 = any(&v29);
						if v32 {
							v49 = clt_r(a1, splat(8u32 as u32));
							v50 = bic_r(v29, v49);
							v53 = clt_r(splat(v30 as u32), bsl_r(v50, splat(8u32 as u32), a1));
							v54 = and_r(v29, v53);
							v55 = any(&v54);
							if v55 {
								v58 = v31;
								v59 = bic_r(v54, v58);
								v63 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v30) as u64)) as u64)), v59);
								v67 = bsl_r(v54, orr_r(v31, ceq_r(v63, a2)), v31);
								v68 = bic_r(v54, v19);
								v69 = any(&v68);
								if v69 {
									v72 = v30.wrapping_add(1u32);
									(v29, v30, v31) = (v68, v72, v67);
									continue 'l6;
								} else {
									v34 = v67;
									break 'b11;
								}
							} else {
								v34 = v31;
								break 'b11;
							}
						} else {
							v34 = v31;
							break 'b11;
						}
					}
					v36 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
					v37 = bic_r(v20, v36);
					v39 = lda_u8(add64(a0, splat64(48u64 as u64)), v37);
					v42 = ceq_r(v39, splat(0u32 as u32));
					v43 = bic_r(v37, v42);
					v46 = bsl_r(v20, bsl_r(v37, bsl_r(v43, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v25 = v46;
					break 'b5;
				}
			} else {
				v25 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i885f3be17fdc1123(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `runs_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i37ed6d8d5388bbf7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v19: u8;
	let mut v34: R<4>;
	v0 = k;
	v15 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v19 as u32)) != 0u32)) {
		sta_u64_o(add64(splat64(a0 as u64), add64(splat64(v15 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v0, a3);
		return ;
	} else {
		v34 = add64(splat64(a0 as u64), add64(splat64(v15 as u64), mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])))));
		sta_u32_o(v34, v0, (lo::<2, 4>(a3)));
		return ;
	}
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i38162c9ee9553c3a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v155: u32;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v195: u32;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: u64;
	let mut v218: bool;
	let mut v227: u64;
	let mut v228: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v326: u64;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v289: u32;
	let mut v295: u64;
	let mut v300: R<2>;
	let mut v302: u32;
	let mut v308: u64;
	let mut v313: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v315: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(41984);
	i9c8e94a77e689ade(cx, fp.wrapping_add(25088), v13, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v13) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(25088), v13, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v13, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140, v141) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v142 = any(&v137);
							if v142 {
								v149 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v150 = and_r(v137, v149);
								v151 = any(&v150);
								if v151 {
									'b24: {
										v155 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v162 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v155.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v165 = splat(if ((v162.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
										v166 = and_r(v150, v165);
										v167 = bic_r(v150, v166);
										v168 = bic_r(v167, v118);
										v169 = any(&v168);
										if v169 {
											v172 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(25088), v168, v125, v128, v138, v134);
											if v172 {
												v183 = bsl_r(v168, add_r(v139, splat(((v162 & 268435455u32)) as u32)), v139);
												(v175, v176, v177) = (v183, v140, v141);
												break 'b24;
											} else {
												v187 = bsl_r(v168, add_r(v140, splat(((v162 & 268435455u32)) as u32)), v140);
												v189 = bsl_r(v168, add_r(v141, splat(1u32 as u32)), v141);
												(v175, v176, v177) = (v139, v187, v189);
												break 'b24;
											}
										} else {
											(v175, v176, v177) = (v139, v140, v141);
											break 'b24;
										}
									}
									v178 = bic_r(v150, v118);
									v179 = any(&v178);
									if v179 {
										v191 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140, v141) = (v178, v191, v175, v176, v177);
										continue 'l12;
									} else {
										(v144, v145, v146) = (v176, v175, v177);
										break 'b17;
									}
								} else {
									(v144, v145, v146) = (v140, v139, v141);
									break 'b17;
								}
							} else {
								(v144, v145, v146) = (v140, v139, v141);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v195 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v195 != 0u32)) {
									v206 = 0u32;
									break 'b29;
								} else {
									v201 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v202 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v201);
									v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v206 = v204;
									break 'b29;
								}
							}
							v207 = v77.wrapping_add(28u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v208);
							v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v212 = 4u32.wrapping_mul(v133);
							v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v218 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v119, v88, 4u32, v217);
							if ((!v218)) {
								return ;
							} else {
								if v120 {
									v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v228 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v119, v88, 7u32, v227);
									if ((!v228)) {
										return ;
									} else {
										if v120 {
											v235 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v236 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v235);
											i4562f707c6534e6a(cx, fp.wrapping_add(25088), v119, v125, v128, v236, v130, v134, 3u32);
											v239 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v240 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v239);
											v241 = (((v207 as u64)) as *const u32).read_unaligned();
											v242 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v241);
											v244 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v245 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v119, v62, v244);
											(v248, v249, v250, v251) = (v119, 0u32, splat(v211 as u32), splat(v206 as u32));
											'l38: loop {
												'b43: {
													v252 = any(&v248);
													if v252 {
														v258 = splat(if ((v249 < v130)) { u32::MAX } else { 0 });
														v259 = and_r(v248, v258);
														v260 = any(&v259);
														if v260 {
															'b50: {
																v263 = v128.wrapping_add(324u64);
																v264 = (((v263 as u64)) as *const u32).read_unaligned();
																v271 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v264.wrapping_mul(v249).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v274 = splat(if ((v271.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
																v275 = and_r(v259, v274);
																v276 = bic_r(v259, v275);
																v277 = bic_r(v276, v118);
																v278 = any(&v277);
																if v278 {
																	v281 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(25088), v277, v125, v128, v249, v134);
																	if v281 {
																		v289 = (((v263 as u64)) as *const u32).read_unaligned();
																		v295 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v289.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v295 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v250))[last(&v277)] as u32));
																		v300 = bsl_r(v277, add_r(v250, splat(((v271 & 268435455u32)) as u32)), v250);
																		(v284, v285) = (v300, v251);
																		break 'b50;
																	} else {
																		v302 = (((v263 as u64)) as *const u32).read_unaligned();
																		v308 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v302.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v308 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v251))[last(&v277)] as u32));
																		v313 = bsl_r(v277, add_r(v251, splat(((v271 & 268435455u32)) as u32)), v251);
																		(v284, v285) = (v250, v313);
																		break 'b50;
																	}
																} else {
																	(v284, v285) = (v250, v251);
																	break 'b50;
																}
															}
															v286 = bic_r(v259, v118);
															v287 = any(&v286);
															if v287 {
																v315 = v249.wrapping_add(1u32);
																(v248, v249, v250, v251) = (v286, v315, v284, v285);
																continue 'l38;
															} else {
																(v254, v255) = (v285, v284);
																break 'b43;
															}
														} else {
															(v254, v255) = (v251, v250);
															break 'b43;
														}
													} else {
														(v254, v255) = (v251, v250);
														break 'b43;
													}
												}
												if v120 {
													(((v240.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v119)] as u32));
													(((v240.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v119)] as u32));
													(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													v326 = v245.wrapping_add(336u64);
													v327 = cat_w(v146, R([vdupq_n_u32(0); 2]));
													v328 = (((v326 as u64)) as *const u64).read_unaligned();
													(((v326 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v328 as u64), v327))[last(&v119)] as u64));
													return ;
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
}

/// `work_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i38313b6d2cd22a0f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<2>;
	let mut v24: u32;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: R<4>;
	let mut v70: R<4>;
	v1 = k;
	v24 = (!63u32);
	v27 = a0.wrapping_add(((((623u32 & v24)) as u64)));
	v30 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v31 = 4u32.wrapping_mul(a1);
	v34 = (64u32.wrapping_add(v31).wrapping_add(63u32) & v24);
	v37 = (v34.wrapping_add(v31).wrapping_add(63u32) & v24);
	v40 = (v37.wrapping_add(v31).wrapping_add(63u32) & v24);
	v42 = 4u32.wrapping_mul(v30.wrapping_add(1u32));
	v45 = (v40.wrapping_add(v42).wrapping_add(63u32) & v24);
	v48 = (v45.wrapping_add(v42).wrapping_add(63u32) & v24);
	v51 = (v48.wrapping_add(v31).wrapping_add(63u32) & v24);
	v54 = (v51.wrapping_add(v31).wrapping_add(63u32) & v24);
	v57 = (v54.wrapping_add(v31).wrapping_add(63u32) & v24);
	v59 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v62 = (v57.wrapping_add(v59).wrapping_add(63u32) & v24);
	v65 = (v62.wrapping_add(v31).wrapping_add(63u32) & v24);
	v68 = (v65.wrapping_add(v59).wrapping_add(63u32) & v24);
	v69 = fla((fp as u64).wrapping_add(3072), 64);
	v70 = add64(splat64(a2 as u64), v69);
	stj_u64(v1, splat64(v27 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(a1 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v30 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v34 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v37 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v40 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v45 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v48 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v51 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v54 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v57 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v62 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v65 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(v68 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i38afa0c483837852(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = icc87fcf96b957315(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i0e444dc46d6179cb(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

