//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0baf11a03708f29(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i328004bd387bf448(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0bdf7527c02df9c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	ibb74257dffa4ae86(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if10a700f0e521554(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i3b93a34183a6bebe(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if13f52157479990c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i995822848498304b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if14f04d0e9c302fc(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v21: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<1>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v145: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v167: bool;
	let mut v146: R<1>;
	let mut v171: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v189: u32;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: u64;
	let mut v248: u32;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v276: u64;
	let mut v278: u32;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: u64;
	let mut v323: u32;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v381: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v382: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	v21 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(34816), v21);
	v83 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = if762121b01fc084b(cx, fp.wrapping_add(34816), v21, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = id2ad57e00e046617(cx, fp.wrapping_add(34816), v21, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v107 = ceq_r(a30, splat(0u32 as u32));
			v108 = v107;
			v109 = and_r(v21, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words1(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 15] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v150 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v151 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34816), v21, v80, v150);
			v152 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v80 as u64) as *const u8, (v152 as u64) as *mut u8, 176);
			v154 = (((v97 as u64)) as *const u64).read_unaligned();
			v156 = ifb8ac3a607b61b54(cx, fp.wrapping_add(41472), v21, v152, ((v154 as u32)));
			v158 = (((v94.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v159 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34816), v21, v80, v158);
			v161 = (((v156.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v167 = i413b360c1f28e939(cx, fp.wrapping_add(34816), v21, v105, 2u32, ((436u32.wrapping_add(4u32.wrapping_mul((((v161 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v167)) {
				return ;
			} else {
				'b18: {
					v171 = (v106 == 0u32);
					if v171 {
						v175 = v107;
						break 'b18;
					} else {
						v175 = splat(if v171 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b21: {
					v176 = v175;
					v177 = and_r(v21, v176);
					v178 = any(&v177);
					if v178 {
						v180 = fla((fp as u64).wrapping_add(22016), 16);
						v182 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v183 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34816), v177, v80, v182);
						v184 = fla((fp as u64).wrapping_add(35072), 16);
						zrob((fp as u64).wrapping_add(35072), &v177, 16);
						stj_u64(v177, splat64(v183 as u64), |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
						v187 = fla((fp as u64).wrapping_add(35080), 16);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						stj_u32(v177, splat(v189 as u32), |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
						v191 = fla((fp as u64).wrapping_add(35840), 16);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(35072), &v177, 16);
						v193 = fla((fp as u64).wrapping_add(22528), 16);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35840), &v177, 16);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(22528), &v177, 16);
						v196 = v151.wrapping_add(388u64);
						v197 = fla((fp as u64).wrapping_add(34816), 16);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v199 = fla((fp as u64).wrapping_add(35840), 24);
						v200 = v159.wrapping_add(332u64);
						v201 = (((v200 as u64)) as *const u32).read_unaligned();
						v203 = v201.wrapping_sub(31u32).wrapping_add(27u32);
						v204 = (fp as u64).wrapping_add(36608);
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v203);
						v206 = (fp as u64).wrapping_add(40960);
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v209 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v210 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v209);
						v212 = ceq_r(v210, splat(4294967295u32 as u32));
						v213 = bic_r(v177, v212);
						(((v196 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v213, v210, splat(0u32 as u32)))[last(&v177)] as u32));
						v216 = v151.wrapping_add(392u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v218 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v218.wrapping_sub(31u32).wrapping_add(28u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v224 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v225 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v224);
						v227 = ceq_r(v225, splat(4294967295u32 as u32));
						v228 = bic_r(v177, v227);
						(((v216 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v228, v225, splat(0u32 as u32)))[last(&v177)] as u32));
						v231 = v151.wrapping_add(396u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v233 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v233.wrapping_sub(31u32).wrapping_add(29u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v239 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v240 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v239);
						v242 = ceq_r(v240, splat(4294967295u32 as u32));
						v243 = bic_r(v177, v242);
						(((v231 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v243, v240, splat(0u32 as u32)))[last(&v177)] as u32));
						v246 = v151.wrapping_add(400u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v248 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v248.wrapping_sub(31u32).wrapping_add(21u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v254 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v255 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v254);
						v257 = ceq_r(v255, splat(4294967295u32 as u32));
						v258 = bic_r(v177, v257);
						(((v246 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v258, v255, splat(0u32 as u32)))[last(&v177)] as u32));
						v261 = v151.wrapping_add(404u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v263 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v263.wrapping_sub(31u32).wrapping_add(22u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v269 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v270 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v269);
						v272 = ceq_r(v270, splat(4294967295u32 as u32));
						v273 = bic_r(v177, v272);
						(((v261 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v273, v270, splat(0u32 as u32)))[last(&v177)] as u32));
						v276 = v151.wrapping_add(408u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v278 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v278.wrapping_sub(31u32).wrapping_add(23u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v284 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v285 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v284);
						v287 = ceq_r(v285, splat(4294967295u32 as u32));
						v288 = bic_r(v177, v287);
						(((v276 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v288, v285, splat(0u32 as u32)))[last(&v177)] as u32));
						v291 = v151.wrapping_add(412u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v293 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v293.wrapping_sub(31u32).wrapping_add(30u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v299 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v300 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v299);
						v302 = ceq_r(v300, splat(4294967295u32 as u32));
						v303 = bic_r(v177, v302);
						(((v291 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v303, v300, splat(0u32 as u32)))[last(&v177)] as u32));
						v306 = v151.wrapping_add(416u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v308 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v308.wrapping_sub(31u32).wrapping_add(7u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v314 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v315 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v314);
						v317 = ceq_r(v315, splat(4294967295u32 as u32));
						v318 = bic_r(v177, v317);
						(((v306 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v318, v315, splat(0u32 as u32)))[last(&v177)] as u32));
						v321 = v151.wrapping_add(420u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v323 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v323.wrapping_sub(31u32).wrapping_add(24u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v329 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v330 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v329);
						v332 = ceq_r(v330, splat(4294967295u32 as u32));
						v333 = bic_r(v177, v332);
						(((v321 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v333, v330, splat(0u32 as u32)))[last(&v177)] as u32));
						v336 = v151.wrapping_add(424u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v338 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v338.wrapping_sub(31u32).wrapping_add(25u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v344 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v345 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v344);
						v347 = ceq_r(v345, splat(4294967295u32 as u32));
						v348 = bic_r(v177, v347);
						(((v336 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v348, v345, splat(0u32 as u32)))[last(&v177)] as u32));
						v351 = v151.wrapping_add(428u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v353 = (((v200 as u64)) as *const u32).read_unaligned();
						i9224481ae554addf(cx, fp.wrapping_add(38400), v177, v159, v353.wrapping_sub(31u32).wrapping_add(26u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v204 as u64); 16], &v177, 24);
						v359 = i43b9c35bdb893fec(cx, fp.wrapping_add(38400), v177, v199);
						v360 = idb29836ce03b58f5(cx, fp.wrapping_add(38400), v177, v197, v199, v359);
						v362 = ceq_r(v360, splat(4294967295u32 as u32));
						v363 = bic_r(v177, v362);
						(((v351 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v363, v360, splat(0u32 as u32)))[last(&v177)] as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v368 = fla((fp as u64).wrapping_add(22016), 176);
				v369 = fla((fp as u64).wrapping_add(27648), 176);
				i81226fa17491c89f(cx, fp.wrapping_add(34816), v21, v80, v156, v159, v106);
				v371 = fla((fp as u64).wrapping_add(47104), 176);
				cpyb((fp as u64).wrapping_add(27648), (fp as u64).wrapping_add(47104), &v21, 176);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27648), &v21, 176);
				v374 = idd21e929a1985e34(cx, fp.wrapping_add(34816), v21, v80, v156, v106);
				(v376, v377, v378) = (v21, a30, splat(0u32 as u32));
				'l22: loop {
					'b27: {
						v379 = any(&v376);
						if v379 {
							v385 = clt_r(v377, splat(v374 as u32));
							v386 = and_r(v376, v385);
							v387 = any(&v386);
							if v387 {
								'b32: {
									v390 = cne_r(v377, splat(0u32 as u32));
									v391 = v390;
									v392 = and_r(v386, v391);
									v393 = any(&v392);
									if v393 {
										v396 = add64(v368, splat64(8u64 as u64));
										v397 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v398 = add64(v368, splat64(40u64 as u64));
										v399 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v400 = i73c14a2d126e57d6(cx, fp.wrapping_add(35840), v392, v397, v398, v399, v377);
										v402 = bsl_r(v392, ceq_r(v400, splat(0u32 as u32)), v390);
										v405 = v402;
										break 'b32;
									} else {
										v405 = v390;
										break 'b32;
									}
								}
								'b35: {
									v406 = v405;
									v407 = and_r(v386, v406);
									v408 = any(&v407);
									if v408 {
										v410 = i709a6b4c62ad10b0(cx, fp.wrapping_add(35840), v407, v368, v377);
										v411 = bsl_r(v407, v410, v405);
										v414 = v411;
										break 'b35;
									} else {
										v414 = v405;
										break 'b35;
									}
								}
								v415 = v414;
								v416 = bic_r(v386, v415);
								v419 = bsl_r(v386, add_r(v378, bsl_r(v416, splat(0u32 as u32), splat(1u32 as u32))), v378);
								if v387 {
									v421 = add_r(v377, splat(a31 as u32));
									(v376, v377, v378) = (v386, v421, v419);
									continue 'l22;
								} else {
									v381 = v419;
									break 'b27;
								}
							} else {
								v381 = v378;
								break 'b27;
							}
						} else {
							v381 = v378;
							break 'b27;
						}
					}
					v382 = i761eaf2154378788(cx, fp.wrapping_add(34816), v21, v381, a30, a31, a27);
					if v110 {
						(((v151.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v106)) as u64))) as u64)) as *mut u32).write_unaligned(v382);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if16aa09456e12389(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v55: u64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	v0 = k;
	v8 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)) % ((w1[j] as u32))) as u32); j += 1; } _o }) };
	v9 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)) / ((w1[j] as u32))) as u32); j += 1; } _o }) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v11); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words1(v9); let w1 = words1(v13); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = ie9aabc8cd7b453df(cx, fp.wrapping_add(14336), v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((fp as u64).wrapping_add(12544), 4);
			v55 = (fp as u64).wrapping_add(12544);
			v26 = (l64(v15)[first(&v22) & 15] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				icae1fcf730273b6f(cx, fp.wrapping_add(14336), v22, v15, v14, v8, v12);
				v34 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			} else {
				i8e8b3de9cb271cce(cx, fp.wrapping_add(14336), v22, v26, v14, v8, v12);
				v38 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((fp as u64).wrapping_add(14336), 104);
		cpy(at((fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((fp as u64).wrapping_add(14376), 104);
		v44 = ld_u32(((fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v45 = fla((fp as u64).wrapping_add(14432), 104);
		v46 = ld_u32(((fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		i6d9a0594eb4f3abf(cx, fp.wrapping_add(14336), v22, a0, v55, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if171996c11444ded(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v161: u32;
	let mut v165: R<1>;
	let mut v167: R<2>;
	v11 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(25088), v11);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = if762121b01fc084b(cx, fp.wrapping_add(25088), v11, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v11, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(16u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v11, v106);
			v108 = bic_r(v11, v107);
			v109 = any(&v108);
			if v109 {
				v112 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v113 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v108, v59, v112);
				v115 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v108, v59, v115);
				v117 = v73.wrapping_add(20u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v108, v59, v118);
				v120 = (((v76 as u64)) as *const u32).read_unaligned();
				v121 = i82b52024c3f6d551(cx, fp.wrapping_add(25088), v108, splat64(v113 as u64), v119, splat64(v116 as u64), v99, v120, 1u32);
				v123 = ceq_r(v121, splat(4294967295u32 as u32));
				v124 = and_r(v108, v123);
				v125 = orr_r(v107, v124);
				v126 = bic_r(v108, v125);
				v127 = any(&v126);
				if v127 {
					v130 = (fp as u64).wrapping_add(20736);
					v131 = v73.wrapping_add(24u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v132);
					v135 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v136 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v135);
					v138 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v142 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v143 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v142);
					v144 = (fp as u64).wrapping_add(22528);
					i22c34b18c1947f56(cx, fp.wrapping_add(25088), v126, v73, v133, v136, 8u32, v138, v140, v143);
					v146 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v146 as u64) as *const u8, (v144 as u64) as *mut u8, 56);
					core::ptr::copy((v144 as u64) as *const u8, (v130 as u64) as *mut u8, 56);
					v150 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v151 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v150);
					v153 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v154 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v153);
					v155 = (((v117 as u64)) as *const u32).read_unaligned();
					v156 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v155);
					v157 = (((v131 as u64)) as *const u32).read_unaligned();
					v158 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v126, v59, v157);
					v159 = i991399ca00d4eed1(cx, fp.wrapping_add(25088), v126, v59, v113, v151, v154, v156, v158, v130, v116, v99, v121, 1u32);
					v161 = (((v116.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v99), splat(3u32 as u32))));
					v167 = add64(splat64(v116 as u64), cat_w(v165, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v116 as u64))) as *mut u8, v165, 1, v126, orr_r(splat(268435456u32 as u32), v159));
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

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1870fda7050dd44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i1054f4bc82c6f17c(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i8f0d94406bac80b9(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = if748fb97547ba4e9(cx, fp.wrapping_add(0), v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if19a0639e1d8e035(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i286e5b5b17917e0d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if19b768013992cd4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = ic442723cd75c1d41(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v25)) as u32), v20);
		v29 = i207757caffb87281(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i207757caffb87281(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<1, 2>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words1(v63)[first(&v58) & 15] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (words1(v38)[first(&v67) & 15] as u32);
					v69 = ie6eebd05aa8ca113(cx, fp.wrapping_add(3584), v67, a0, a1, a2, 4u32, v68);
					v70 = bsl_r(v67, splat(v69 as u32), v60);
					v71 = bic_r(v58, v67);
					(v58, v59, v60) = (v71, v67, v70);
					continue 'l3;
				} else {
					v73 = bsl_r(v44, v60, v41);
					v49 = v73;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1ae5bb4013a8e8f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v27: R<1>;
	let mut v58: R<1>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: u32;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v186: u32;
	let mut v187: bool;
	let mut v238: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v288: R<1>;
	let mut v289: u32;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: bool;
	let mut v290: bool;
	let mut v203: u32;
	let mut v207: u32;
	let mut v208: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v258: u32;
	let mut v263: u32;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v226: bool;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v310: u32;
	let mut v312: bool;
	let mut v340: bool;
	let mut v231: R<1>;
	let mut v233: u32;
	let mut v277: u32;
	let mut v315: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v349: u32;
	let mut v353: u32;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v380: bool;
	let mut v285: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v395: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v335: u32;
	let mut v370: u32;
	let mut v415: bool;
	let mut v426: R<1>;
	let mut v427: u32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v555: u32;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v433: bool;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v568: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v543: u32;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v446: u32;
	let mut v450: u32;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v464: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v470: u32;
	let mut v585: u32;
	let mut v588: u32;
	let mut v592: u32;
	let mut v596: u32;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v604: R<1>;
	let mut v605: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v610: u64;
	let mut v612: i64;
	let mut v613: i32;
	let mut v615: u32;
	let mut v618: i64;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v924: u64;
	let mut v925: u32;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v643: bool;
	let mut v657: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v966: u64;
	let mut v968: u32;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v540: u32;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v667: bool;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v921: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v521: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v527: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v675: u32;
	let mut v680: u32;
	let mut v684: u32;
	let mut v685: u32;
	let mut v689: u32;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v703: u32;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v709: u32;
	let mut v533: bool;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v538: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v731: u64;
	let mut v732: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v737: R<1>;
	let mut v918: u32;
	let mut v738: bool;
	let mut v766: bool;
	let mut v740: R<1>;
	let mut v770: R<1>;
	let mut v773: R<1>;
	let mut v741: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v755: u64;
	let mut v756: u32;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: u32;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v764: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v778: bool;
	let mut v881: R<1>;
	let mut v882: u32;
	let mut v883: R<1>;
	let mut v818: R<1>;
	let mut v820: R<1>;
	let mut v825: bool;
	let mut v786: u32;
	let mut v788: R<1>;
	let mut v791: R<1>;
	let mut v884: bool;
	let mut v830: u32;
	let mut v831: u32;
	let mut v832: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v838: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v886: R<1>;
	let mut v844: bool;
	let mut v845: R<1>;
	let mut v848: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v798: u32;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v860: R<1>;
	let mut v907: u32;
	let mut v910: R<1>;
	let mut v912: R<2>;
	let mut v913: R<1>;
	let mut v861: bool;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(44544), v27);
	v91 = (fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = if762121b01fc084b(cx, fp.wrapping_add(44544), v27, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = id2ad57e00e046617(cx, fp.wrapping_add(44544), v27, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v27, v135);
			v137 = bic_r(v27, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v148 = (fp as u64).wrapping_add(26880);
					i8e5c1daca7a0df65(cx, fp.wrapping_add(44544), v144, v88, v105);
					v150 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = ifb8ac3a607b61b54(cx, fp.wrapping_add(44544), v144, v88, v155);
					v157 = i804e1108b4c7ead8(cx, fp.wrapping_add(44544), v144, v88, v105);
					v159 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(504u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					(v164, v165) = (v144, 0u32);
					'l12: loop {
						'b17: {
							v166 = any(&v164);
							if v166 {
								v169 = splat(if ((v165 < v157)) { u32::MAX } else { 0 });
								v170 = and_r(v164, v169);
								v171 = any(&v170);
								if v171 {
									'b22: {
										v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v165));
										v178 = (((v156.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
										v182 = (((v156.wrapping_add(((v175.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v186 = (((v156.wrapping_add(((v175.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (v186 == 0u32);
										if v187 {
											v191 = bsl_r(v170, splat(if ((v182 > 0u32)) { u32::MAX } else { 0 }), splat(if v187 { u32::MAX } else { 0 }));
											v194 = v191;
											break 'b22;
										} else {
											v194 = splat(if v187 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v195 = v194;
										v196 = and_r(v170, v195);
										v197 = any(&v196);
										if v197 {
											'b39: {
												v203 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v178)) as u64))) as u64)) as *const u32).read_unaligned();
												v207 = (((v156.wrapping_add(((v203.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (v207 != 0u32);
												v209 = splat(if v208 { u32::MAX } else { 0 });
												v210 = and_r(v196, v209);
												v211 = any(&v210);
												if v211 {
													v226 = if2e464d386ad9d37(cx, fp.wrapping_add(44544), v210, v156, v203);
													v227 = bsl_r(v210, splat(if v226 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
													v230 = v227;
													break 'b39;
												} else {
													v230 = splat(if v208 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v231 = bsl_r(v196, v230, splat(if false { u32::MAX } else { 0 }));
											v214 = v231;
											break 'b34;
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v217 = v156.wrapping_add(((v175.wrapping_add(8u32) as u64)));
									v218 = v214;
									v219 = bic_r(v170, v218);
									v221 = (words1(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[first(&v170) & 15] as u32);
									(((v217 as u64)) as *mut u32).write_unaligned(v221);
									v223 = bic_r(v170, v143);
									v224 = any(&v223);
									if v224 {
										v233 = v165.wrapping_add(1u32);
										(v164, v165) = (v223, v233);
										continue 'l12;
									} else {
										(v236, v237) = (v144, 0u32);
										break 'b17;
									}
								} else {
									(v236, v237) = (v144, 0u32);
									break 'b17;
								}
							} else {
								(v236, v237) = (v144, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v238 = any(&v236);
								if v238 {
									v241 = splat(if ((v237 < v157)) { u32::MAX } else { 0 });
									v242 = and_r(v236, v241);
									v243 = any(&v242);
									if v243 {
										'b35: {
											v247 = 2784u32.wrapping_add(16u32.wrapping_mul(v237));
											v250 = v156.wrapping_add(((v247.wrapping_add(8u32) as u64)));
											v251 = (((v250 as u64)) as *const u32).read_unaligned();
											v253 = (((v251 & 1u32)) != 0u32);
											if v253 {
												v258 = (((v156.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
												v263 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v258)) as u64))) as u64)) as *const u32).read_unaligned();
												v267 = (((v156.wrapping_add(((v263.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = id01adf3c515e9a5b(cx, fp.wrapping_add(46592), v242, v156, v157, v159, v267, v267);
												v269 = bsl_r(v242, splat(if v268 { u32::MAX } else { 0 }), splat(if v253 { u32::MAX } else { 0 }));
												v272 = v269;
												break 'b35;
											} else {
												v272 = splat(if v253 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v273 = v272;
											v274 = and_r(v242, v273);
											v275 = any(&v274);
											if v275 {
												v277 = (((v250 as u64)) as *const u32).read_unaligned();
												(((v250 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v282 = bic_r(v242, v143);
										v283 = any(&v282);
										if v283 {
											v285 = v237.wrapping_add(1u32);
											(v236, v237) = (v282, v285);
											continue 'l17;
										} else {
											(v288, v289) = (v144, 0u32);
											break 'b25;
										}
									} else {
										(v288, v289) = (v144, 0u32);
										break 'b25;
									}
								} else {
									(v288, v289) = (v144, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v290 = any(&v288);
									if v290 {
										v293 = splat(if ((v289 < v157)) { u32::MAX } else { 0 });
										v294 = and_r(v288, v293);
										v295 = any(&v294);
										if v295 {
											'b49: {
												v299 = 2784u32.wrapping_add(16u32.wrapping_mul(v289));
												v303 = (((v156.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v304 = (v303 == 0u32);
												v305 = splat(if v304 { u32::MAX } else { 0 });
												v306 = and_r(v294, v305);
												v310 = (((base_on(&v306, (v156.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v312 = (v304 & ((v310 > 0u32)));
												if v312 {
													v315 = i4171421778da960e(cx, fp.wrapping_add(44544), v294, v156, v157, v159, v289);
													v316 = bsl_r(v294, splat(if v315 { u32::MAX } else { 0 }), splat(if v312 { u32::MAX } else { 0 }));
													v319 = v316;
													break 'b49;
												} else {
													v319 = splat(if v312 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v320 = v319;
												v321 = and_r(v294, v320);
												v322 = any(&v321);
												if v322 {
													v326 = v156.wrapping_add(((v299.wrapping_add(8u32) as u64)));
													v327 = (((v326 as u64)) as *const u32).read_unaligned();
													(((v326 as u64)) as *mut u32).write_unaligned(((v327 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v332 = bic_r(v294, v143);
											v333 = any(&v332);
											if v333 {
												v335 = v289.wrapping_add(1u32);
												(v288, v289) = (v332, v335);
												continue 'l25;
											} else {
												(v338, v339) = (v144, 0u32);
												break 'b38;
											}
										} else {
											(v338, v339) = (v144, 0u32);
											break 'b38;
										}
									} else {
										(v338, v339) = (v144, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v340 = any(&v338);
										if v340 {
											v343 = splat(if ((v339 < v157)) { u32::MAX } else { 0 });
											v344 = and_r(v338, v343);
											v345 = any(&v344);
											if v345 {
												'b62: {
													v349 = 2784u32.wrapping_add(16u32.wrapping_mul(v339));
													v353 = (((v156.wrapping_add(((v349.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v356 = splat(if ((((v353 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v357 = and_r(v344, v356);
													v358 = any(&v357);
													if v358 {
														(((v156.wrapping_add(((v349.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v367 = bic_r(v344, v143);
												v368 = any(&v367);
												if v368 {
													v370 = v339.wrapping_add(1u32);
													(v338, v339) = (v367, v370);
													continue 'l38;
												} else {
													(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v380 = any(&v373);
											if v380 {
												v389 = splat(if ((v374 < v157)) { u32::MAX } else { 0 });
												v390 = and_r(v373, v389);
												v391 = any(&v390);
												if v391 {
													'b75: {
														v395 = 2784u32.wrapping_add(16u32.wrapping_mul(v374));
														v398 = (((v156.wrapping_add(((v395 as u64))) as u64)) as *const u32).read_unaligned();
														v402 = (((v156.wrapping_add(((v395.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v406 = (((v156.wrapping_add(((v395.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v408 = splat(if ((v406 != 0u32)) { u32::MAX } else { 0 });
														v409 = and_r(v390, v408);
														v410 = bic_r(v390, v409);
														v411 = bic_r(v410, v143);
														v412 = any(&v411);
														if v412 {
															v415 = ibaa39831924aa0e7(cx, fp.wrapping_add(44544), v411, v156, v157, v159, v374);
															(v426, v427, v428, v429, v430, v431, v432) = (v411, 0u32, v375, v376, v377, v378, v379);
															'l74: loop {
																v433 = any(&v426);
																if v433 {
																	v436 = splat(if ((v427 < v402)) { u32::MAX } else { 0 });
																	v437 = and_r(v426, v436);
																	v438 = any(&v437);
																	if v438 {
																		'b100: {
																			'b96: {
																				v446 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v398.wrapping_add(v427))) as u64))) as u64)) as *const u32).read_unaligned();
																				v450 = (((v156.wrapping_add(((v446.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v452 = splat(if ((v450 == 0u32)) { u32::MAX } else { 0 });
																				v453 = and_r(v437, v452);
																				v454 = bic_r(v437, v453);
																				v456 = splat(if ((v450 == 2u32)) { u32::MAX } else { 0 });
																				v457 = and_r(v454, v456);
																				v458 = bsl_r(v457, splat(3u32 as u32), splat(0u32 as u32));
																				v459 = orr_r(v453, v457);
																				v460 = bic_r(v454, v459);
																				v464 = (((base_on(&v460, (v156.wrapping_add(((v446.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v466 = splat(if ((v464 == 4294967295u32)) { u32::MAX } else { 0 });
																				v467 = bic_r(v460, v466);
																				v470 = (words1(bsl_r(v460, bsl_r(v467, splat(2u32 as u32), splat(1u32 as u32)), v458))[first(&v437) & 15] as u32);
																				if v415 {
																					if ((v470 == 3u32)) {
																						(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v438 {
																				'b114: {
																					if ((v470 == 0u32)) {
																						v491 = bsl_r(v437, add_r(v428, splat(1u32 as u32)), v428);
																						(v495, v496, v497, v498) = (v491, v429, v430, v431);
																						break 'b114;
																					} else {
																						if ((v470 == 1u32)) {
																							v502 = bsl_r(v437, add_r(v429, splat(1u32 as u32)), v429);
																							(v495, v496, v497, v498) = (v428, v502, v430, v431);
																							break 'b114;
																						} else {
																							if ((v470 == 2u32)) {
																								v507 = bsl_r(v437, add_r(v430, splat(1u32 as u32)), v430);
																								(v495, v496, v497, v498) = (v428, v429, v507, v431);
																								break 'b114;
																							} else {
																								v510 = bsl_r(v437, add_r(v431, splat(1u32 as u32)), v431);
																								(v495, v496, v497, v498) = (v428, v429, v430, v510);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v499 = (v470 == 2u32);
																					if v499 {
																						'b132: {
																							v516 = (((v156.wrapping_add(((v446.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v520 = (((v156.wrapping_add(((v446.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (v516 == v520);
																							v522 = splat(if v521 { u32::MAX } else { 0 });
																							v523 = bic_r(v437, v522);
																							v524 = any(&v523);
																							if v524 {
																								v533 = id01adf3c515e9a5b(cx, fp.wrapping_add(46592), v523, v156, v157, v159, v516, v520);
																								v534 = bsl_r(v523, splat(if v533 { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																								v537 = v534;
																								break 'b132;
																							} else {
																								v537 = splat(if v521 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v538 = bsl_r(v437, v537, splat(if v499 { u32::MAX } else { 0 }));
																						v527 = v538;
																						break 'b129;
																					} else {
																						v527 = splat(if v499 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v528 = v527;
																				v529 = and_r(v437, v528);
																				v531 = bsl_r(v529, add_r(v432, splat(1u32 as u32)), v432);
																				(v479, v480, v481, v482, v483) = (v495, v496, v497, v498, v531);
																				break 'b100;
																			} else {
																				(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																				break 'b100;
																			}
																		}
																		v484 = bic_r(v437, v143);
																		v485 = any(&v484);
																		if v485 {
																			v540 = v427.wrapping_add(1u32);
																			(v426, v427, v428, v429, v430, v431, v432) = (v484, v540, v479, v480, v481, v482, v483);
																			continue 'l74;
																		} else {
																			(v418, v419, v420, v421, v422) = (v479, v480, v481, v482, v483);
																			break 'b75;
																		}
																	} else {
																		(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																		break 'b75;
																	}
																} else {
																	(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																	break 'b75;
																}
															}
														} else {
															(v418, v419, v420, v421, v422) = (v375, v376, v377, v378, v379);
															break 'b75;
														}
													}
													v423 = bic_r(v390, v143);
													v424 = any(&v423);
													if v424 {
														v543 = v374.wrapping_add(1u32);
														(v373, v374, v375, v376, v377, v378, v379) = (v423, v543, v418, v419, v420, v421, v422);
														continue 'l52;
													} else {
														(v382, v383, v384, v385, v386) = (v418, v419, v420, v422, v421);
														break 'b65;
													}
												} else {
													(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
													break 'b65;
												}
											} else {
												(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
												break 'b65;
											}
										}
										if v145 {
											v547 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v382));
											v549 = add_r(v547, mul_r(splat(4u32 as u32), v383));
											v551 = add_r(v549, mul_r(splat(4u32 as u32), v384));
											(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v385, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v568 = any(&v554);
													if v568 {
														v579 = splat(if ((v555 < v157)) { u32::MAX } else { 0 });
														v580 = and_r(v554, v579);
														v581 = any(&v580);
														if v581 {
															'b97: {
																v585 = 2784u32.wrapping_add(16u32.wrapping_mul(v555));
																v588 = (((v156.wrapping_add(((v585 as u64))) as u64)) as *const u32).read_unaligned();
																v592 = (((v156.wrapping_add(((v585.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v596 = (((v156.wrapping_add(((v585.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v598 = splat(if ((v596 != 0u32)) { u32::MAX } else { 0 });
																v599 = and_r(v580, v598);
																v600 = any(&v599);
																if v600 {
																	v604 = bsl_r(v599, add_r(v556, splat(1u32 as u32)), v556);
																	v605 = (fp as u64).wrapping_add(44544);
																	core::ptr::copy((v88 as u64) as *const u8, (v605 as u64) as *mut u8, 176);
																	v607 = i2dc35f8d6b6a65ab(cx, fp.wrapping_add(54272), v599, v605, v153, v555);
																	v608 = (fp as u64).wrapping_add(50944);
																	i751108fbacea0a97(cx, fp.wrapping_add(54272), v599, v605, v607);
																	v610 = (fp as u64).wrapping_add(62976);
																	core::ptr::copy((v610 as u64) as *const u8, (v608 as u64) as *mut u8, 80);
																	v612 = i419597057b67e460(cx, fp.wrapping_add(54272), v599, v608, v555, 0u32);
																	v613 = (v612 as i32);
																	core::ptr::copy((v88 as u64) as *const u8, (v605 as u64) as *mut u8, 176);
																	v615 = i2dc35f8d6b6a65ab(cx, fp.wrapping_add(54272), v599, v605, v153, v555);
																	i751108fbacea0a97(cx, fp.wrapping_add(54272), v599, v605, v615);
																	core::ptr::copy((v610 as u64) as *const u8, (v608 as u64) as *mut u8, 80);
																	v618 = i419597057b67e460(cx, fp.wrapping_add(54272), v599, v608, v555, 1u32);
																	v619 = (v618 as u32);
																	v620 = ceq_r(v557, splat(0u32 as u32));
																	v622 = orr_r(v620, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(splat(v613 as u32).0[r]), vreinterpretq_s32_u32(v558.0[r])) }]));
																	v623 = ceq_r(splat(v613 as u32), v558);
																	v627 = orr_r(v622, and_r(v623, clt_r(splat(v619 as u32), v559)));
																	v628 = and_r(v599, v627);
																	v629 = bsl_r(v628, splat(v613 as u32), v558);
																	v630 = bsl_r(v628, splat(v619 as u32), v559);
																	v631 = bsl_r(v628, splat(v596 as u32), v557);
																	(v634, v635, v636, v637, v638) = (v599, v604, v631, v629, v630);
																	break 'b97;
																} else {
																	(v634, v635, v636, v637, v638) = (v58, v556, v557, v558, v559);
																	break 'b97;
																}
															}
															'b111: {
																v639 = bic_r(v580, v634);
																v640 = bic_r(v639, v143);
																v641 = any(&v640);
																if v641 {
																	v643 = ibaa39831924aa0e7(cx, fp.wrapping_add(44544), v640, v156, v157, v159, v555);
																	(v657, v658, v659, v660, v661, v662, v663, v664, v665, v666) = (v640, 0u32, v560, v561, v562, v563, v564, v565, v566, v567);
																	'l110: loop {
																		v667 = any(&v657);
																		if v667 {
																			v670 = splat(if ((v658 < v592)) { u32::MAX } else { 0 });
																			v671 = and_r(v657, v670);
																			v672 = any(&v671);
																			if v672 {
																				'b136: {
																					'b135: {
																						v675 = v588.wrapping_add(v658);
																						v680 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v675)) as u64))) as u64)) as *const u32).read_unaligned();
																						v684 = (((v156.wrapping_add(((v680.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v685 = v680.wrapping_add(48u32);
																						v689 = (((v156.wrapping_add(((v680.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v691 = splat(if ((v689 == 0u32)) { u32::MAX } else { 0 });
																						v692 = and_r(v671, v691);
																						v693 = bic_r(v671, v692);
																						v695 = splat(if ((v689 == 2u32)) { u32::MAX } else { 0 });
																						v696 = and_r(v693, v695);
																						v697 = bsl_r(v696, splat(3u32 as u32), splat(0u32 as u32));
																						v698 = orr_r(v692, v696);
																						v699 = bic_r(v693, v698);
																						v703 = (((base_on(&v699, (v156.wrapping_add(((v680.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v705 = splat(if ((v703 == 4294967295u32)) { u32::MAX } else { 0 });
																						v706 = bic_r(v699, v705);
																						v709 = (words1(bsl_r(v699, bsl_r(v706, splat(2u32 as u32), splat(1u32 as u32)), v697))[first(&v671) & 15] as u32);
																						if v643 {
																							if ((v709 == 3u32)) {
																								(v718, v719, v720, v721, v722, v723, v724, v725) = (v659, v660, v661, v662, v663, v664, v665, v666);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v672 {
																						v731 = v156.wrapping_add(((v680.wrapping_add(8u32) as u64)));
																						v732 = (((v731 as u64)) as *const u32).read_unaligned();
																						(v735, v736, v737) = (v671, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v738 = any(&v735);
																								if v738 {
																									'b147: {
																										v766 = (v736 < 8u32);
																										if v766 {
																											v770 = bsl_r(v735, ceq_r(v737, splat(4294967295u32 as u32)), splat(if v766 { u32::MAX } else { 0 }));
																											v773 = v770;
																											break 'b147;
																										} else {
																											v773 = splat(if v766 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v774 = v773;
																									v775 = and_r(v735, v774);
																									v776 = any(&v775);
																									if v776 {
																										'b160: {
																											v778 = (v732 != 0u32);
																											if v778 {
																												v786 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v736))) as u64))) as u64)) as *const u32).read_unaligned();
																												v788 = bsl_r(v775, splat(if ((v786 == v732)) { u32::MAX } else { 0 }), splat(if v778 { u32::MAX } else { 0 }));
																												v791 = v788;
																												break 'b160;
																											} else {
																												v791 = splat(if v778 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v792 = v791;
																										v793 = and_r(v775, v792);
																										v794 = bsl_r(v793, splat(v736 as u32), v737);
																										v795 = bic_r(v775, v143);
																										v796 = any(&v795);
																										if v796 {
																											v798 = v736.wrapping_add(1u32);
																											(v735, v736, v737) = (v795, v798, v794);
																											continue 'l141;
																										} else {
																											v740 = v794;
																											break 'b146;
																										}
																									} else {
																										v740 = v737;
																										break 'b146;
																									}
																								} else {
																									v740 = v737;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v741 = bic_r(v671, v143);
																								if any(&v741) { (((v156.wrapping_add(((v680.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v740)[last(&v741)] as u32)); }
																								v746 = ceq_r(v740, splat(4294967295u32 as u32));
																								v747 = (v709 == 0u32);
																								v749 = and_r(v746, splat(if v747 { u32::MAX } else { 0 }));
																								v750 = and_r(v741, v749);
																								v752 = bsl_r(v750, add_r(v659, splat(1u32 as u32)), v659);
																								v755 = v156.wrapping_add(((v680.wrapping_add(28u32) as u64)));
																								v756 = (((base_on(&v741, (v755 as u64)) as u64)) as *const u32).read_unaligned();
																								v758 = cgt_r(splat(v756 as u32), v660);
																								v759 = and_r(v741, v758);
																								v760 = (((base_on(&v759, (v755 as u64)) as u64)) as *const u32).read_unaligned();
																								v761 = bsl_r(v759, splat(v760 as u32), v660);
																								v762 = i1db8fb321c4dd022(cx, fp.wrapping_add(44544), v741, v156, v680);
																								v764 = bsl_r(v741, add_r(v661, splat(v762 as u32)), v661);
																								if v747 {
																									v802 = bsl_r(v741, add_r(v662, splat(1u32 as u32)), v662);
																									v804 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v662));
																									{ let i = words1(v804); stj_u32(v741, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v811, v812, v813, v814, v815) = (v802, v663, v664, v665, v666);
																									break 'b152;
																								} else {
																									if ((v709 == 1u32)) {
																										v818 = bsl_r(v741, add_r(v663, splat(1u32 as u32)), v663);
																										v820 = add_r(v547, mul_r(splat(4u32 as u32), v663));
																										{ let i = words1(v820); stj_u32(v741, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v811, v812, v813, v814, v815) = (v662, v818, v664, v665, v666);
																										break 'b152;
																									} else {
																										'b165: {
																											v825 = (v709 == 2u32);
																											if v825 {
																												'b171: {
																													v830 = (((base_on(&v741, (v156.wrapping_add(((v685.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v831 = (((base_on(&v741, (v731 as u64)) as u64)) as *const u32).read_unaligned();
																													v832 = (v830 == v831);
																													v833 = splat(if v832 { u32::MAX } else { 0 });
																													v834 = bic_r(v741, v833);
																													v835 = any(&v834);
																													if v835 {
																														v844 = id01adf3c515e9a5b(cx, fp.wrapping_add(46592), v834, v156, v157, v159, v830, v831);
																														v845 = bsl_r(v834, splat(if v844 { u32::MAX } else { 0 }), splat(if v832 { u32::MAX } else { 0 }));
																														v848 = v845;
																														break 'b171;
																													} else {
																														v848 = splat(if v832 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v849 = bsl_r(v741, v848, splat(if v825 { u32::MAX } else { 0 }));
																												v838 = v849;
																												break 'b165;
																											} else {
																												v838 = splat(if v825 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v839 = v838;
																											v840 = and_r(v741, v839);
																											v841 = bic_r(v741, v839);
																											v842 = any(&v840);
																											if v842 {
																												v852 = bsl_r(v840, add_r(v664, splat(1u32 as u32)), v664);
																												v854 = add_r(v549, mul_r(splat(4u32 as u32), v664));
																												{ let i = words1(v854); stj_u32(v840, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v860 = v852;
																												break 'b178;
																											} else {
																												v860 = v664;
																												break 'b178;
																											}
																										}
																										v861 = any(&v841);
																										if v861 {
																											if v825 {
																												v866 = bsl_r(v841, add_r(v665, splat(1u32 as u32)), v665);
																												v868 = add_r(v549, mul_r(splat(4u32 as u32), v665));
																												{ let i = words1(v868); stj_u32(v841, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v811, v812, v813, v814, v815) = (v662, v663, v860, v866, v666);
																												break 'b152;
																											} else {
																												v874 = bsl_r(v841, add_r(v666, splat(1u32 as u32)), v666);
																												v876 = add_r(v551, mul_r(splat(4u32 as u32), v666));
																												{ let i = words1(v876); stj_u32(v841, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v811, v812, v813, v814, v815) = (v662, v663, v860, v665, v874);
																												break 'b152;
																											}
																										} else {
																											(v811, v812, v813, v814, v815) = (v662, v663, v860, v665, v666);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v881, v882, v883) = (v741, 0u32, splat(v685 as u32));
																							'l157: loop {
																								'b170: {
																									v884 = any(&v881);
																									if v884 {
																										v889 = splat(if ((v882 < v684)) { u32::MAX } else { 0 });
																										v890 = and_r(v881, v889);
																										v891 = any(&v890);
																										if v891 {
																											v894 = add_r(v883, splat(8u32 as u32));
																											v897 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v890, v894), 1);
																											v902 = bsl_r(v890, add_r(v883, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v897)))), v883);
																											v903 = bic_r(v890, v143);
																											v904 = any(&v903);
																											if v904 {
																												v907 = v882.wrapping_add(1u32);
																												(v881, v882, v883) = (v903, v907, v902);
																												continue 'l157;
																											} else {
																												v886 = v902;
																												break 'b170;
																											}
																										} else {
																											v886 = v883;
																											break 'b170;
																										}
																									} else {
																										v886 = v883;
																										break 'b170;
																									}
																								}
																								if v643 {
																									v910 = add_r(v886, splat(12u32 as u32));
																									v912 = add64(splat64(v156 as u64), cat_w(v910, R([vdupq_n_u32(0); 1])));
																									v913 = ld_u32(base_on(&v741, 0u64.wrapping_add((v156 as u64))), ix_on(v741, v910), 1);
																									{ let i = words1(v910); stj_u32(v741, orr_r(v913, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v718, v719, v720, v721, v722, v723, v724, v725) = (v752, v761, v764, v811, v812, v813, v814, v815);
																									break 'b136;
																								} else {
																									(v718, v719, v720, v721, v722, v723, v724, v725) = (v752, v761, v764, v811, v812, v813, v814, v815);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v718, v719, v720, v721, v722, v723, v724, v725) = (v659, v660, v661, v662, v663, v664, v665, v666);
																						break 'b136;
																					}
																				}
																				v726 = bic_r(v671, v143);
																				v727 = any(&v726);
																				if v727 {
																					v918 = v658.wrapping_add(1u32);
																					(v657, v658, v659, v660, v661, v662, v663, v664, v665, v666) = (v726, v918, v718, v719, v720, v721, v722, v723, v724, v725);
																					continue 'l110;
																				} else {
																					(v646, v647, v648, v649, v650, v651, v652, v653) = (v718, v719, v720, v721, v722, v723, v724, v725);
																					break 'b111;
																				}
																			} else {
																				(v646, v647, v648, v649, v650, v651, v652, v653) = (v659, v660, v661, v662, v663, v664, v665, v666);
																				break 'b111;
																			}
																		} else {
																			(v646, v647, v648, v649, v650, v651, v652, v653) = (v659, v660, v661, v662, v663, v664, v665, v666);
																			break 'b111;
																		}
																	}
																} else {
																	(v646, v647, v648, v649, v650, v651, v652, v653) = (v560, v561, v562, v563, v564, v565, v566, v567);
																	break 'b111;
																}
															}
															v654 = bic_r(v580, v143);
															v655 = any(&v654);
															if v655 {
																v921 = v555.wrapping_add(1u32);
																(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v654, v921, v635, v636, v637, v638, v646, v647, v648, v649, v650, v651, v652, v653);
																continue 'l76;
															} else {
																(v570, v571, v572, v573, v574, v575, v576) = (v635, v647, v646, v648, v636, v637, v638);
																break 'b87;
															}
														} else {
															(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
															break 'b87;
														}
													} else {
														(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
														break 'b87;
													}
												}
												if v145 {
													'b105: {
														v924 = v156.wrapping_add(476u64);
														v925 = i165189c2a8d57ede(cx, fp.wrapping_add(44544), v144, v156, v157);
														(((v924 as u64)) as *mut u32).write_unaligned(v925);
														(((v156.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v570)[last(&v144)] as u32));
														(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v571)[last(&v144)] as u32));
														(((v156.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v382)[last(&v144)] as u32));
														(((v160 as u64)) as *mut u32).write_unaligned(v161);
														(((v156.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v383)[last(&v144)] as u32));
														(((v156.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v547)[last(&v144)] as u32));
														(((v156.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v384)[last(&v144)] as u32));
														(((v156.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v549)[last(&v144)] as u32));
														(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v144)] as u32));
														(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v551)[last(&v144)] as u32));
														(((v156.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v144)] as u32));
														(((v156.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v385)[last(&v144)] as u32));
														(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v573)[last(&v144)] as u32));
														v953 = cne_r(v574, splat(0u32 as u32));
														v954 = and_r(v144, v953);
														v955 = any(&v954);
														if v955 {
															(((v156.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v574)[last(&v954)] as u32));
															(((v156.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v575)[last(&v954)] as i32));
															(((v156.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v576)[last(&v954)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v966 = v113.wrapping_add(412u64);
													v968 = (((v156.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v966 as u64)) as *mut u32).write_unaligned(v968.wrapping_sub(320u32));
													v972 = cne_r(v570, splat(0u32 as u32));
													v973 = and_r(v144, v972);
													v974 = any(&v973);
													if v974 {
														(((v114 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v574))[last(&v973)] as u32));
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
									}
								}
							}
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

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1c1d4f2651583da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = id83dadd0288a68b2(cx, fp.wrapping_add(4096), v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

