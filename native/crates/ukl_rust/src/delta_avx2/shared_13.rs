//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a3403e1514558a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ic166d7e81d7fd33e(cx, fp.wrapping_add(10752), v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let mut b = bits(&v45); if b != 0 { let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let mut b = bits(&v56); if b != 0 { let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i7c3b73c74c0c6278(cx, fp.wrapping_add(10752), v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let mut b = bits(&v82); if b != 0 { let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	stg_u32_o((0u64.wrapping_add((v18 as u64))) as *mut u8, v89, 1, v2, bsl_r(v93, splat(4294967295u32 as u32), v36));
	return ;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a42ef4ccb325aaa(cx: Cx) {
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
	i11314c9c4d18aa7b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a50cb5cf3b9012d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i62e6ec39c651dc13(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `intern_made_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a9a8b2607c71d00(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v8, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7680), 176);
	v54 = (l64(v53)[first(&v8) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v8, v57);
	v59 = bic_r(v8, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if ((v44 == 0u32)) {
				v65 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
				v67 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v59, v65);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v60 {
				if ((0u32 < v46)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v59, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v59, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v59, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v59, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v140 = v137.wrapping_add(0u64);
								v141 = (((v140 as u64)) as *const u32).read_unaligned();
								v142 = i3da52405010071fc(cx, fp.wrapping_add(28672), v110, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v140 as u64)) as *const u32).read_unaligned();
								v146 = i3da52405010071fc(cx, fp.wrapping_add(28672), v110, v138, v145);
								v148 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v149 = v144.wrapping_sub(v148);
								v152 = v149;
								break 'b25;
							} else {
								v152 = v43;
								break 'b25;
							}
						}
						v154 = (words1(bsl_r(v132, splat(0u32 as u32), splat(v152 as u32)))[first(&v59) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v59, v87, v154);
						if v60 {
							v157 = v80.wrapping_add(1u32);
							if v60 {
								if ((v157 < v46)) {
									v80 = v157;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v59);
		return ;
	} else {
		return ;
	}
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aa2a867bdff25af(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v56: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
						v31 = fla((fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 7] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v39 = (fp as u64).wrapping_add(6656);
							v40 = (fp as u64).wrapping_add(18432);
							i65e65f30ed254d82(cx, fp.wrapping_add(9728), v22, a0, v12, v39.wrapping_sub(v40));
							break 'b9;
						} else {
							v44 = (fp as u64).wrapping_add(6656);
							v45 = (fp as u64).wrapping_add(18432);
							i74545e635a39fc7e(cx, fp.wrapping_add(9728), v22, v32, v12, v44.wrapping_sub(v45));
							break 'b9;
						}
					}
					cpy(l64(v30), at((fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v56 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						(v11, v12, v13) = (v22, v56, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae353e92f00b1d5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i9ad6a1f46aa60d6e(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b0782fec1436168(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v13: R<1>;
	let mut v57: bool;
	let mut v58: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<1>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v146: R<1>;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v214: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v221: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v228: u32;
	let mut v231: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v147: R<1>;
	let mut v247: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v284: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v645: u64;
	let mut v646: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v343: R<1>;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v372: u32;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v421: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v460: u32;
	let mut v461: u32;
	let mut v464: i32;
	let mut v465: u64;
	let mut v468: i32;
	let mut v472: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v499: bool;
	let mut v485: R<1>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v490: u32;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v398: u32;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v501: R<1>;
	let mut v589: R<1>;
	let mut v590: u32;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v566: R<1>;
	let mut v503: u32;
	let mut v504: u32;
	let mut v505: u32;
	let mut v507: i32;
	let mut v508: u64;
	let mut v511: i32;
	let mut v513: i32;
	let mut v514: u32;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v527: u32;
	let mut v528: u32;
	let mut v530: i32;
	let mut v531: u64;
	let mut v534: i32;
	let mut v536: i32;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v545: u32;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v567: bool;
	let mut v601: R<2>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v611: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v630: R<1>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v638: R<1>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v586: u32;
	v13 = k;
	v57 = false;
	v58 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(63488);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(46592), v13, v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(8704), 176);
	v85 = (l64(v84)[first(&v13) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = i1589d6829c219f01(cx, fp.wrapping_add(46592), v13, a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i31c96e1c255d59d3(cx, fp.wrapping_add(46592), v13, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v78) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v13, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words1(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((fp as u64).wrapping_add(20992), 176);
			v151 = fla((fp as u64).wrapping_add(26624), 176);
			v152 = (fp as u64).wrapping_add(26624);
			v153 = (fp as u64).wrapping_add(59392);
			ia5e178780baf8034(cx, fp.wrapping_add(46592), v13, v80, v95, v98, v152.wrapping_sub(v153));
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26624), &v13, 176);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v158);
			v160 = (fp as u64).wrapping_add(32256);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (fp as u64).wrapping_add(32264);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v168 = (((v160.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v170 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v171 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v170);
			v173 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v174 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v173);
			v175 = fla((fp as u64).wrapping_add(21016), 176);
			v176 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v178 = lda_u32_o(add64(v176, splat64(332u64 as u64)), v13);
			v181 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v182 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v183 = sub_r(v178, splat(1u32 as u32));
			v184 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 176)) as *const u64).read_unaligned();
			v185 = (fp as u64).wrapping_add(34304);
			v186 = (fp as u64).wrapping_add(49152);
			i5e967c0cfff14e76(cx, fp.wrapping_add(46592), v13, v184, v183, v185.wrapping_sub(v186));
			v189 = fla((fp as u64).wrapping_add(34304), 24);
			v190 = iaceb956aa1528065(cx, fp.wrapping_add(46592), v13, v189);
			v191 = ic19a04bf325cab9f(cx, fp.wrapping_add(46592), v13, splat64(v160 as u64), v189, v190);
			v193 = ceq_r(v191, splat(4294967295u32 as u32));
			v194 = bic_r(v13, v193);
			v195 = bsl_r(v194, splat(0u32 as u32), v178);
			v196 = add_r(v195, splat(2u32 as u32));
			v198 = add_r(v196, mul_r(splat(2u32 as u32), v181));
			v199 = (fp as u64).wrapping_add(46592);
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v201 = (((v199 as u64)) as *const u64).read_unaligned();
			v202 = (fp as u64).wrapping_add(46600);
			v203 = (((v202 as u64)) as *const u32).read_unaligned();
			v207 = (((v201.wrapping_add(((v203.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v209 = (((v199 as u64)) as *const u64).read_unaligned();
			v210 = (((v202 as u64)) as *const u32).read_unaligned();
			v214 = (((v209.wrapping_add(((v210.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v216 = (((v199 as u64)) as *const u64).read_unaligned();
			v217 = (((v202 as u64)) as *const u32).read_unaligned();
			v221 = (((v216.wrapping_add(((v217.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v223 = (((v199 as u64)) as *const u64).read_unaligned();
			v224 = (((v202 as u64)) as *const u32).read_unaligned();
			v228 = (((v223.wrapping_add(((v224.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v231 = v228.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v235 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v239 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v241, v242, v243, v244, v245, v246) = (v13, 0u32, splat(if v57 { u32::MAX } else { 0 }), splat(if v57 { u32::MAX } else { 0 }), splat(v58 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v247 = any(&v241);
					if v247 {
						v251 = clt_r(splat(v242 as u32), v198);
						v252 = and_r(v241, v251);
						v253 = any(&v252);
						if v253 {
							'b24: {
								v256 = if5fd3037391552d5(cx, fp.wrapping_add(46592), v252, v150, v171, v195, v198, v242, v239, a30, a31, a27);
								v258 = (v256.wrapping_shr(32u64 as u32) as u32);
								v261 = clt_r(a30, splat(((v256 as u32)) as u32));
								v262 = and_r(v252, v261);
								v263 = bic_r(v252, v261);
								v265 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v267 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v239 as u64))) as *const u32, a30.0[r], v262.0[r]) }]);
								v268 = bsl_r(v263, splat(4294967295u32 as u32), v267);
								v269 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v243);
								v270 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v244);
								v271 = bsl_r(v252, splat(4294967295u32 as u32), v245);
								v273 = cne_r(v268, splat(4294967295u32 as u32));
								v274 = and_r(v252, v273);
								v275 = any(&v274);
								if v275 {
									v278 = fla((fp as u64).wrapping_add(38656), 32);
									v279 = fla((fp as u64).wrapping_add(39680), 32);
									v280 = (fp as u64).wrapping_add(39680);
									v281 = (fp as u64).wrapping_add(54272);
									i9d4cda67b0af839a(cx, fp.wrapping_add(46592), v274, v150, v171, v174, v195, v268, v280.wrapping_sub(v281));
									v284 = add64(v278, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38656).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39680).wrapping_add(0u64), iota(0), 32), &v274, 24);
									v288 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v290 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v292 = ld_u32(((fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v293 = bsl_r(v274, v288, v269);
									v294 = bsl_r(v274, v290, v270);
									v295 = bsl_r(v274, v292, v271);
									(v298, v299, v300) = (v293, v294, v295);
									break 'b24;
								} else {
									(v298, v299, v300) = (v269, v270, v271);
									break 'b24;
								}
							}
							'b27: {
								v301 = v298;
								v302 = and_r(v252, v301);
								v303 = bic_r(v252, v301);
								v304 = any(&v302);
								if v304 {
									v306 = fla((fp as u64).wrapping_add(38656), 32);
									v307 = iaceb956aa1528065(cx, fp.wrapping_add(46592), v302, v306);
									v310 = v307;
									break 'b27;
								} else {
									v310 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v311 = bsl_w(v303, splat64(0u64 as u64), v310);
								if v304 {
									v313 = fla((fp as u64).wrapping_add(38656), 32);
									v314 = ic19a04bf325cab9f(cx, fp.wrapping_add(46592), v302, splat64(v160 as u64), v313, v311);
									v317 = v314;
									break 'b30;
								} else {
									v317 = splat(v58 as u32);
									break 'b30;
								}
							}
							v318 = bsl_r(v303, splat(4294967295u32 as u32), v317);
							v319 = and_r(v298, v299);
							v320 = ceq_r(v318, splat(4294967295u32 as u32));
							v321 = and_r(v319, v320);
							v322 = mul_r(splat(2u32 as u32), a30);
							v325 = add64(splat64(a28 as u64), mul64(cat_w(v322, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v326 = v321;
							v327 = bic_r(v252, v326);
							{ let i = words1(v322); stj_u32(v252, bsl_r(v327, splat(4294967295u32 as u32), v268), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v330 = add_r(v322, splat(1u32 as u32));
							v333 = add64(splat64(a28 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v334 = lo::<1, 2>(v311);
							{ let i = words1(v330); stj_u32(v252, v334, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v338, v339, v340) = (v252, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v341 = any(&v338);
									if v341 {
										v352 = and_r(v321, clt_r(splat(v339 as u32), a30));
										v355 = and_r(v352, ceq_r(v340, splat(4294967295u32 as u32)));
										v356 = and_r(v338, v355);
										v357 = any(&v356);
										if v357 {
											'b41: {
												v360 = 2u32.wrapping_mul(v339);
												v363 = a28.wrapping_add((((v360 as u64)).wrapping_mul(4u64)));
												v364 = (((v363 as u64)) as *const u32).read_unaligned();
												v365 = (v364 != 4294967295u32);
												if v365 {
													v372 = (((a28.wrapping_add((((v360.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v374 = bsl_r(v356, ceq_r(splat(v372 as u32), v334), splat(if v365 { u32::MAX } else { 0 }));
													v377 = v374;
													break 'b41;
												} else {
													v377 = splat(if v365 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v378 = v377;
												v379 = and_r(v356, v378);
												v380 = any(&v379);
												if v380 {
													v382 = (((v363 as u64)) as *const u32).read_unaligned();
													v383 = fla((fp as u64).wrapping_add(41984), 32);
													v384 = (fp as u64).wrapping_add(41984);
													v385 = (fp as u64).wrapping_add(54272);
													i9d4cda67b0af839a(cx, fp.wrapping_add(46592), v379, v150, v171, v174, v195, splat(v382 as u32), v384.wrapping_sub(v385));
													v388 = fla((fp as u64).wrapping_add(38656), 32);
													v389 = i13b0cf0af4dedba8(cx, fp.wrapping_add(46592), v379, v383, v388);
													v390 = bsl_r(v379, v389, v377);
													v393 = v390;
													break 'b47;
												} else {
													v393 = v377;
													break 'b47;
												}
											}
											v394 = v393;
											v395 = and_r(v356, v394);
											v396 = bsl_r(v395, splat(v339 as u32), v340);
											if v357 {
												v398 = v339.wrapping_add(1u32);
												(v338, v339, v340) = (v356, v398, v396);
												continue 'l31;
											} else {
												v343 = v396;
												break 'b36;
											}
										} else {
											v343 = v340;
											break 'b36;
										}
									} else {
										v343 = v340;
										break 'b36;
									}
								}
								'b42: {
									v345 = and_r(v321, ceq_r(v343, splat(4294967295u32 as u32)));
									v346 = v345;
									v347 = and_r(v252, v346);
									v348 = bic_r(v252, v346);
									v349 = any(&v347);
									if v349 {
										v401 = fla((fp as u64).wrapping_add(38656), 32);
										v402 = ief67ee6676453ef7(cx, fp.wrapping_add(46592), v347, v401);
										v405 = v402;
										break 'b42;
									} else {
										v405 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b49: {
									v406 = bsl_r(v348, splat(0u32 as u32), v405);
									v407 = bsl_r(v348, splat(0u32 as u32), splat(1u32 as u32));
									v408 = (fp as u64).wrapping_add(42240);
									v409 = (fp as u64).wrapping_add(49664);
									icabe9f72f5ce9c33(cx, fp.wrapping_add(46592), v252, v407, a30, a31, a27, v408.wrapping_sub(v409));
									v412 = (fp as u64).wrapping_add(42752);
									icabe9f72f5ce9c33(cx, fp.wrapping_add(46592), v252, v406, a30, a31, a27, v412.wrapping_sub(v409));
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v416 = (((v199 as u64)) as *const u64).read_unaligned();
									v417 = (((v202 as u64)) as *const u32).read_unaligned();
									v421 = (((v416.wrapping_add(((v417.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v423 = (((v199 as u64)) as *const u64).read_unaligned();
									v424 = (((v202 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v430 = (((v199 as u64)) as *const u64).read_unaligned();
									v431 = (((v202 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v436 = fla((fp as u64).wrapping_add(42240), 8);
									v437 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v440 = and_r(v345, clt_r(add_r(splat(v421 as u32), v437), splat(v214 as u32)));
									v441 = v440;
									v442 = and_r(v252, v441);
									v443 = fla((fp as u64).wrapping_add(42752), 8);
									v444 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v448 = and_r(v440, cle_r(add_r(add_r(splat(v428 as u32), v444), v406), splat(v221 as u32)));
									v449 = v448;
									v450 = and_r(v252, v449);
									v451 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v455 = and_r(v448, clt_r(add_r(splat(v435 as u32), v451), splat(v231 as u32)));
									v456 = and_r(v252, v455);
									v457 = any(&v456);
									if v457 {
										core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
										v460 = (((v202 as u64)) as *const u32).read_unaligned();
										v461 = v460.wrapping_add(88u32);
										v464 = (((v461 & ((!0u32)))) as i32);
										v465 = (((v199 as u64)) as *const u64).read_unaligned();
										v468 = (((v465.wrapping_add(((v461 as u64))) as u64)) as *const i32).read_unaligned();
										v472 = ((v464.wrapping_add(v468.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v428);
										v473 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v474 = add_r(splat(v472 as u32), v473);
										v475 = fla((fp as u64).wrapping_add(44800), 4);
										v476 = fla((fp as u64).wrapping_add(38664), 32);
										v477 = ld_u32(((fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let p = ((fp as u64).wrapping_add(44800)) as *mut u32; let v: R<1> = v477; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v456.0[r], v.0[r], o)); } }
										(v496, v497, v498) = (v456, v246, v474);
										'l48: loop {
											'b58: {
												v499 = any(&v496);
												if v499 {
													v550 = fla((fp as u64).wrapping_add(38656), 32);
													v551 = fla((fp as u64).wrapping_add(45056), 4);
													v552 = i409deee3acdcbf1a(cx, fp.wrapping_add(46592), v496, v550, v475, v551);
													v553 = bsl_r(v496, v552, v497);
													v554 = cne_r(v552, splat(0u32 as u32));
													v557 = and_r(v554, cne_r(v553, splat(4294967295u32 as u32)));
													v558 = and_r(v496, v557);
													v559 = any(&v558);
													if v559 {
														(v564, v565, v566) = (v558, 0u32, v498);
														'l60: loop {
															v567 = any(&v564);
															if v567 {
																v570 = clt_r(splat(v565 as u32), v553);
																v571 = and_r(v564, v570);
																v572 = any(&v571);
																if v572 {
																	v576 = bsl_r(v571, add_r(v566, splat(1u32 as u32)), v566);
																	v578 = add64(splat64(v168 as u64), cat_w(v566, R([vdupq_n_u32(0); 1])));
																	v579 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r)) }]);
																	v580 = 8u32.wrapping_mul(v565);
																	{ let i = words1(v566); stj_u8(v571, and_r(R([{ let r = 0usize; vshlq_u32(v579.0[r], vdupq_n_s32(-(((v580 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v572 {
																		v586 = v565.wrapping_add(1u32);
																		(v564, v565, v566) = (v571, v586, v576);
																		continue 'l60;
																	} else {
																		(v496, v497, v498) = (v558, v553, v576);
																		continue 'l48;
																	}
																} else {
																	(v496, v497, v498) = (v558, v553, v566);
																	continue 'l48;
																}
															} else {
																(v496, v497, v498) = (v558, v553, v566);
																continue 'l48;
															}
														}
													} else {
														v501 = v553;
														break 'b58;
													}
												} else {
													v501 = v497;
													break 'b58;
												}
											}
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v503 = (((v202 as u64)) as *const u32).read_unaligned();
											v504 = v503.wrapping_add(64u32);
											v505 = (!7u32);
											v507 = (((v504 & v505)) as i32);
											v508 = (((v199 as u64)) as *const u64).read_unaligned();
											v511 = (((v508.wrapping_add(((v504 as u64))) as u64)) as *const i32).read_unaligned();
											v513 = v507.wrapping_add(v511.wrapping_mul((8i64 as i32)));
											v514 = (v513 as u32);
											v515 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v518 = add_r(splat(v514 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v515)));
											v520 = add64(splat64(v168 as u64), cat_w(v518, R([vdupq_n_u32(0); 1])));
											v521 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v518); stj_u64(v456, cat_w(add_r(add_r(splat(v428 as u32), v521), v406), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v527 = (((v202 as u64)) as *const u32).read_unaligned();
											v528 = v527.wrapping_add(72u32);
											v530 = (((v528 & v505)) as i32);
											v531 = (((v199 as u64)) as *const u64).read_unaligned();
											v534 = (((v531.wrapping_add(((v528 as u64))) as u64)) as *const i32).read_unaligned();
											v536 = v530.wrapping_add(v534.wrapping_mul((8i64 as i32)));
											v537 = (v536 as u32);
											v538 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v541 = add_r(splat(v537 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v538)));
											{ let i = words1(v541); stj_u64(v456, v311, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v545 = v207.wrapping_add(v421);
											v546 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v548 = bsl_r(v456, add_r(splat(v545 as u32), v546), splat(4294967295u32 as u32));
											(v481, v482) = (v548, v501);
											break 'b49;
										}
									} else {
										(v481, v482) = (splat(4294967295u32 as u32), v246);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words1(a30); stj_u32(v252, v481, |j| ((0u64.wrapping_add((v235 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v485 = bic_r(v252, v455);
									v487 = i8e40625a592b06d0(cx, fp.wrapping_add(46592), v252, bsl_r(v485, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v488 = fla((fp as u64).wrapping_add(44800), 4);
									v490 = i8e40625a592b06d0(cx, fp.wrapping_add(46592), v252, bsl_r(v485, splat(0u32 as u32), v406), a30, a31, a27);
									{ let p = ((fp as u64).wrapping_add(44800)) as *mut u32; let v: R<1> = splat(v490 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v252.0[r], v.0[r], o)); } }
									v493 = and_r(v252, v109);
									v494 = any(&v493);
									if v494 {
										v589 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(44800)) as *const u32).add(8 * r)) }]);
										v590 = (((fp as u64).wrapping_add(44800).wrapping_add(first(&v493) as u64 * 4)) as *const u32).read_unaligned();
										i3ac2702be93355fc(cx, fp.wrapping_add(46592), v493, v160, v207, v421, v487, v435, v428, v590);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v597 = and_r(v298, cne_r(v300, splat(4294967295u32 as u32)));
									v598 = and_r(v252, v597);
									v599 = any(&v598);
									if v599 {
										'b70: {
											v601 = fla((fp as u64).wrapping_add(45056), 4);
											{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = v318; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v598.0[r], v.0[r], o)); } }
											v605 = and_r(ceq_r(v299, R([vdupq_n_u32(0); 1])), v320);
											v606 = and_r(v598, v605);
											v607 = bic_r(v598, v605);
											v608 = any(&v606);
											if v608 {
												v614 = fla((fp as u64).wrapping_add(38656), 32);
												v615 = ic19a04bf325cab9f(cx, fp.wrapping_add(46592), v606, splat64(v160 as u64), v614, v311);
												v616 = cne_r(v615, splat(4294967295u32 as u32));
												v617 = v616;
												v618 = and_r(v606, v617);
												v619 = v207.wrapping_add(v421);
												v620 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v624 = and_r(v616, clt_r(v615, add_r(splat(v619 as u32), v620)));
												v625 = bic_r(v606, v624);
												{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = bsl_r(v625, splat(0u32 as u32), v615); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v606.0[r], v.0[r], o)); } }
												v630 = v615;
												break 'b70;
											} else {
												v630 = v482;
												break 'b70;
											}
										}
										v631 = and_r(v607, v346);
										v632 = bic_r(v607, v346);
										{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = v481; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v631.0[r], v.0[r], o)); } }
										v634 = and_r(v632, v326);
										v638 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v235 as u64))) as *const u32, v343.0[r], v634.0[r]) }]);
										{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<1> = v638; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v634.0[r], v.0[r], o)); } }
										v641 = add64(splat64(v171 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
										v642 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r)) }]);
										{ let i = words1(v300); stj_u32(v598, v642, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v611 = v630;
										break 'b67;
									} else {
										v611 = v482;
										break 'b67;
									}
								}
								(v241, v242, v243, v244, v245, v246) = (v252, v258, v298, v299, v300, v611);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v645 = v106.wrapping_add(380u64);
					v646 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 176)) as *const u32).read_unaligned();
					(((v645 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v646)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b090b68d226b0d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64, a5: u64) {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u64;
	v0 = k;
	v15 = 8u32.wrapping_mul(a2);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i3da52405010071fc(cx, fp.wrapping_add(23552), v0, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i3da52405010071fc(cx, fp.wrapping_add(23552), v0, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i3da52405010071fc(cx, fp.wrapping_add(23552), v0, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(6656);
	v59 = (fp as u64).wrapping_add(31232);
	ib129ece75dbaddad(cx, fp.wrapping_add(23552), v0, v23, v29, v37, v43, v49, v57, a3, v58.wrapping_sub(v59));
	v62 = (fp as u64).wrapping_add(6688);
	(((v62 as u64)) as *mut u64).write_unaligned(a4);
	v64 = (fp as u64).wrapping_add(17920);
	v65 = a5.wrapping_add(v64);
	core::ptr::copy((v58 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	return ;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4640514ea70cc7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i1a24eaf414c40895(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v2, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v26);
		v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v2, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v43 = (((v36.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v36.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v47 = (((v31 as u64)) as *const u64).read_unaligned();
		v49 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v49 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			if ((v45 != 0u32)) {
				v60 = (((v41.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v60;
				break 'b3;
			} else {
				v55 = 0u32;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b98efeb56ccb513(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<2>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v59: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v365: R<2>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v306: R<1>;
	let mut v307: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v376: bool;
	let mut v308: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v395: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v543: R<1>;
	let mut v333: u32;
	let mut v356: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v441: bool;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v455: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v458: u64;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v456: bool;
	let mut v521: R<1>;
	let mut v522: u64;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v541: R<1>;
	let mut v482: u64;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v493: R<1>;
	let mut v494: R<2>;
	let mut v496: R<1>;
	let mut v498: R<2>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(50688);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(33792), v17, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(7936), 176);
	v76 = (l64(v75)[first(&v17) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = if873a0907899c359(cx, fp.wrapping_add(33792), v17, a3, a27);
	v80 = ceq_r(v78, splat(4294967295u32 as u32));
	v81 = and_r(v17, v80);
	v82 = bic_r(v17, v81);
	v83 = any(&v82);
	if v83 {
		v85 = (words1(v78)[first(&v82) & 7] as u32);
		v86 = i27891ce86ca6cef4(cx, fp.wrapping_add(33792), v82, a3, v85);
		v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v82);
		v89 = mul_r(v78, v88);
		v92 = add64(splat64(a1 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v82);
		v95 = mul_r(v78, v94);
		v97 = add64(splat64(a2 as u64), cat_w(v95, R([vdupq_n_u32(0); 1])));
		v101 = mul_r(v78, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v104 = add64(splat64(a4 as u64), v103);
		v105 = add64(splat64(a5 as u64), v103);
		v107 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v101.0[r], v82.0[r]) }]);
		v108 = cne_r(v107, splat(0u32 as u32));
		v109 = v108;
		v110 = bic_r(v82, v109);
		v112 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v101.0[r], v110.0[r]) }]);
		v115 = orr_r(v108, cne_r(v112, splat(0u32 as u32)));
		v116 = and_r(v82, v115);
		v117 = orr_r(v81, v116);
		v118 = bic_r(v82, v117);
		v119 = any(&v118);
		if v119 {
			v124 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(8u32 as u32)), a28);
			v125 = lda_u32(a3, v118);
			v130 = lda_u32_o(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v125), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v118);
			v132 = cge_r(v124, v130);
			v133 = and_r(v118, v132);
			v134 = orr_r(v117, v133);
			v135 = bic_r(v118, v134);
			v136 = any(&v135);
			if v136 {
				v140 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v89.0[r], v135.0[r]) }]);
				v141 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v135, v71, v140);
				v143 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v89.0[r], v135.0[r]) }]);
				v144 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v135, v71, v143);
				v146 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u32, v89.0[r], v135.0[r]) }]);
				v147 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v135, v71, v146);
				v149 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u32, v89.0[r], v135.0[r]) }]);
				v150 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v135, v71, v149);
				v152 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v89.0[r], v135.0[r]) }]);
				v153 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v135, v71, v152);
				v155 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u32, v89.0[r], v135.0[r]) }]);
				v156 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v135, v71, v155);
				v157 = add64(v153, splat64(324u64 as u64));
				v158 = lda_u32(v157, v135);
				v165 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v135);
				v168 = cne_r(R([{ let r = 0usize; vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v169 = and_r(v135, v168);
				v170 = orr_r(v134, v169);
				v171 = bic_r(v135, v170);
				v172 = any(&v171);
				if v172 {
					'b11: {
						v175 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v171, v95), 1);
						v177 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v171, v95), 1);
						v178 = (words1(v175)[first(&v171) & 7] as u32);
						v179 = i475c7a9cc94008ae(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
						v180 = lda_u32(v157, v171);
						v187 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v124), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171);
						v188 = i175e70350fa30a40(cx, fp.wrapping_add(33792), v171, v141, v187, v175);
						v189 = add64(v156, splat64(320u64 as u64));
						v190 = lda_u32(v189, v171);
						v191 = sub_r(v190, splat(1u32 as u32));
						v193 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u32, v89.0[r], v171.0[r]) }]);
						v194 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v171, v71, v193);
						v196 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u32, v89.0[r], v171.0[r]) }]);
						v197 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v171, v71, v196);
						v199 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u32, v89.0[r], v171.0[r]) }]);
						v200 = i6c2029adf23c09f0(cx, fp.wrapping_add(33792), v171, v71, v199);
						v201 = fla((fp as u64).wrapping_add(22784), 56);
						v202 = (l64(v194)[first(&v171) & 7] as u64);
						v204 = eq64(v194, splat64(v202 as u64));
						v205 = bic_r(v171, v204);
						v206 = (l64(v197)[first(&v171) & 7] as u64);
						v208 = eq64(v197, splat64(v206 as u64));
						v209 = bic_r(v171, v208);
						v210 = orr_r(v205, v209);
						v211 = (l64(v200)[first(&v171) & 7] as u64);
						v213 = eq64(v200, splat64(v211 as u64));
						v214 = bic_r(v171, v213);
						v215 = orr_r(v210, v214);
						v216 = any(&v215);
						if v216 {
							v219 = (l64(v92)[first(&v171) & 7] as u64);
							v220 = (words1(v177)[first(&v171) & 7] as u32);
							v221 = (fp as u64).wrapping_add(22784);
							v222 = (fp as u64).wrapping_add(37376);
							i012cb8e6f104af88(cx, fp.wrapping_add(33792), v171, v219, v194, v197, 5u32, v220, 2u32, v200, v221.wrapping_sub(v222));
							break 'b11;
						} else {
							v226 = (l64(v92)[first(&v171) & 7] as u64);
							v227 = (words1(v177)[first(&v171) & 7] as u32);
							v228 = (fp as u64).wrapping_add(22784);
							v229 = (fp as u64).wrapping_add(37376);
							i457f0031d8d30ec0(cx, fp.wrapping_add(33792), v171, v226, v202, v206, 5u32, v227, 2u32, v211, v228.wrapping_sub(v229));
							break 'b11;
						}
					}
					v234 = ld_u32(((fp as u64).wrapping_add(22784).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v235 = lda_u32(v157, v171);
					v242 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v235, v124), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v171);
					v243 = v242;
					v244 = i5361ec7f980dc932(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
					v245 = cne_r(v244, splat(4294967295u32 as u32));
					v246 = (words1(v177)[first(&v171) & 7] as u32);
					v247 = i5ad62aff66bca574(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178, v246);
					v248 = i7456c84abe93af6c(cx, fp.wrapping_add(33792), v171, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247);
					v249 = and_r(v248, v191);
					(v251, v252, v253, v254, v255) = (v171, 0u32, v249, splat(if false { u32::MAX } else { 0 }), v48);
					'l12: loop {
						'b17: {
							v256 = any(&v251);
							if v256 {
								v262 = cle_r(splat(v252 as u32), v191);
								v263 = and_r(v251, v262);
								v264 = any(&v263);
								if v264 {
									'b22: {
										v267 = add64(v156, splat64(384u64 as u64));
										v270 = add64(v267, cat_w(mul_r(splat(16u32 as u32), v253), R([vdupq_n_u32(0); 1])));
										v271 = { let mut b = bits(&v263); let mut o = [0; 8]; if b != 0 { let a = l64(v270);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v273 = ceq_r(v271, splat(0u32 as u32));
										v274 = and_r(v263, v273);
										v275 = any(&v274);
										if v275 {
											v279 = { let mut b = bits(&v274); let mut o = [0; 8]; if b != 0 { let a = l64(v270); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v124, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v280 = bsl_r(v274, v279, v271);
											v283 = v280;
											break 'b22;
										} else {
											v283 = v271;
											break 'b22;
										}
									}
									'b29: {
										v285 = ceq_r(v283, splat(0u32 as u32));
										v286 = and_r(v263, v285);
										v287 = any(&v286);
										if v287 {
											v289 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v254);
											v290 = lda_u32(v189, v286);
											v292 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v290));
											v294 = lda_u32(add64(v156, splat64(324u64 as u64)), v286);
											v297 = add_r(v292, mul_r(mul_r(splat(8u32 as u32), v294), v253));
											(v306, v307) = (v286, 0u32);
											'l28: loop {
												'b41: {
													v308 = any(&v306);
													if v308 {
														v316 = lda_u32(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v306);
														v318 = clt_r(splat(v307 as u32), v316);
														v319 = and_r(v306, v318);
														v320 = any(&v319);
														if v320 {
															v326 = add64(v156, cat_w(add_r(v297, splat(8u32.wrapping_mul(v307) as u32)), R([vdupq_n_u32(0); 1])));
															v327 = ia6b3ca7a83a5c030(cx, fp.wrapping_add(33792), v319, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v307);
															sta_u64(v326, v319, v327);
															v329 = bic_r(v319, v170);
															v330 = any(&v329);
															if v330 {
																v333 = v307.wrapping_add(1u32);
																(v306, v307) = (v329, v333);
																continue 'l28;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v310 = bic_r(v286, v170);
												v311 = orr_r(v255, v310);
												(v300, v301) = (v311, v289);
												break 'b29;
											}
										} else {
											(v300, v301) = (v255, v254);
											break 'b29;
										}
									}
									'b42: {
										v302 = bic_r(v263, v300);
										v303 = bic_r(v302, v170);
										v304 = any(&v303);
										if v304 {
											v336 = sub_r(v283, splat(1u32 as u32));
											v337 = (words1(v175)[first(&v303) & 7] as u32);
											v338 = (words1(v177)[first(&v303) & 7] as u32);
											v339 = i1d645807e5a43cff(cx, fp.wrapping_add(33792), v303, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247, v336, v337, v338);
											v340 = v339;
											v341 = and_r(v303, v340);
											v342 = orr_r(v300, v341);
											v343 = bic_r(v303, v342);
											v344 = bic_r(v343, v170);
											v347 = bsl_r(v344, and_r(add_r(v253, splat(1u32 as u32)), v191), v253);
											(v350, v351) = (v342, v347);
											break 'b42;
										} else {
											(v350, v351) = (v300, v253);
											break 'b42;
										}
									}
									v352 = bic_r(v263, v350);
									v353 = bic_r(v352, v170);
									v354 = any(&v353);
									if v354 {
										v356 = v252.wrapping_add(1u32);
										(v251, v252, v253, v254, v255) = (v353, v356, v351, v301, v350);
										continue 'l12;
									} else {
										(v258, v259) = (v351, v301);
										break 'b17;
									}
								} else {
									(v258, v259) = (v253, v254);
									break 'b17;
								}
							} else {
								(v258, v259) = (v253, v254);
								break 'b17;
							}
						}
						if v172 {
							'b27: {
								v359 = v245;
								v360 = and_r(v171, v359);
								v361 = bic_r(v171, v359);
								v362 = any(&v360);
								if v362 {
									v365 = add64(v156, splat64(384u64 as u64));
									v370 = add64(v365, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let mut b = bits(&v360); if b != 0 { let a = l64(v370); let xs = words1(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									v375 = v259;
									break 'b27;
								} else {
									v375 = splat(if v59 { u32::MAX } else { 0 });
									break 'b27;
								}
							}
							'b38: {
								v376 = any(&v361);
								if v376 {
									'b43: {
										v378 = and_r(v247, splat(2147483647u32 as u32));
										v380 = add_r(mul_r(v177, splat(8u32 as u32)), v378);
										v382 = lda_u32_o(add64(v150, splat64(324u64 as u64)), v361);
										v388 = lda_u32_o(add64(v150, cat_w(add_r(add_r(v382, mul_r(splat(128u32 as u32), v380)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v361);
										v389 = cne_r(v388, splat(0u32 as u32));
										v390 = v389;
										v391 = and_r(v361, v390);
										v392 = any(&v391);
										if v392 {
											v401 = add64(v156, splat64(384u64 as u64));
											v406 = add64(v401, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v407 = icd94847200edb749(cx, fp.wrapping_add(33792), v391, splat64(v71 as u64), v141, v150, v201, v153, v124);
											{ let mut b = bits(&v391); if b != 0 { let a = l64(v406); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v407))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v414 = ceq_r(v259, R([vdupq_n_u32(0); 1]));
									v415 = and_r(v361, v414);
									v416 = bic_r(v361, v414);
									v417 = bsl_r(v415, splat(if false { u32::MAX } else { 0 }), v375);
									v418 = any(&v416);
									if v418 {
										'b56: {
											v422 = and_r(v389, cne_r(v234, splat(0u32 as u32)));
											v423 = and_r(v416, v422);
											v424 = bic_r(v416, v422);
											v425 = any(&v423);
											if v425 {
												v428 = fla((fp as u64).wrapping_add(28416), 128);
												v429 = ie35ca42cc1486de8(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v428);
												v430 = ibef233758586ce27(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v150, v201, v378, v428, v429);
												v432 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v433 = and_r(v423, v432);
												v434 = bic_r(v423, v432);
												v435 = ceq_r(v430, splat(0u32 as u32));
												v436 = bsl_r(v433, v435, v417);
												v437 = any(&v434);
												if v437 {
													'b63: {
														v443 = v435;
														v444 = and_r(v434, v443);
														v445 = bic_r(v434, v443);
														v446 = any(&v444);
														if v446 {
															'b66: {
																v449 = ceq_r(v179, splat(4294967295u32 as u32));
																v450 = v449;
																v451 = bic_r(v444, v450);
																v452 = any(&v451);
																if v452 {
																	v458 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v71 as u64) as *const u8, (v458 as u64) as *mut u8, 176);
																	v466 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v451);
																	v467 = i58df30277d277f84(cx, fp.wrapping_add(41472), v451, splat64(v458 as u64), v156, v258, v429, v466);
																	v469 = bsl_r(v451, ceq_r(v467, splat(4294967295u32 as u32)), v449);
																	v472 = v469;
																	break 'b66;
																} else {
																	v472 = v449;
																	break 'b66;
																}
															}
															v473 = bsl_r(v444, v472, v436);
															v455 = v473;
															break 'b63;
														} else {
															v455 = v436;
															break 'b63;
														}
													}
													v456 = any(&v445);
													if v456 {
														'b72: {
															v476 = ceq_r(and_r(v430, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v477 = v476;
															v478 = and_r(v445, v477);
															v479 = any(&v478);
															if v479 {
																v482 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v71 as u64) as *const u8, (v482 as u64) as *mut u8, 176);
																v484 = fla((fp as u64).wrapping_add(39424), 56);
																cpyb((fp as u64).wrapping_add(39424), (fp as u64).wrapping_add(22784), &v478, 56);
																v486 = ld_u64(((fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
																v487 = fla((fp as u64).wrapping_add(39456), 56);
																v488 = ld_u32(((fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
																v493 = lda_u32_o(add64(v486, mul64(cat_w(add_r(v488, v378), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v478);
																v494 = i6c2029adf23c09f0(cx, fp.wrapping_add(41984), v478, v482, v493);
																v496 = sub_r(and_r(v430, splat(268435455u32 as u32)), splat(1u32 as u32));
																v498 = lda_u64_o(add64(v494, splat64(600u64 as u64)), v478);
																v504 = lda_u32_o(add64(v494, add64(v498, cat_w(mul_r(splat(4u32 as u32), v496), R([vdupq_n_u32(0); 1])))), v478);
																v506 = bsl_r(v478, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v476);
																v509 = v506;
																break 'b72;
															} else {
																v509 = v476;
																break 'b72;
															}
														}
														v510 = bsl_r(v445, v509, v455);
														v440 = v510;
														break 'b56;
													} else {
														v440 = v455;
														break 'b56;
													}
												} else {
													v440 = v436;
													break 'b56;
												}
											} else {
												v440 = v417;
												break 'b56;
											}
										}
										v441 = any(&v424);
										if v441 {
											'b69: {
												v512 = ceq_r(v179, splat(4294967295u32 as u32));
												v513 = v512;
												v514 = bic_r(v424, v513);
												v515 = any(&v514);
												if v515 {
													v521 = lda_u32_o(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v514);
													v522 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v522 as u64) as *mut u8, 176);
													v530 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v514);
													v531 = i58df30277d277f84(cx, fp.wrapping_add(41472), v514, splat64(v522 as u64), v156, v258, v521, v530);
													v532 = cne_r(v531, splat(4294967295u32 as u32));
													v533 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
													v534 = and_r(v532, splat(1));
													v537 = bsl_r(v514, ceq_r(v534, and_r(v533, splat(1))), v512);
													v540 = v537;
													break 'b69;
												} else {
													v540 = v512;
													break 'b69;
												}
											}
											v541 = bsl_r(v424, v540, v440);
											v395 = v541;
											break 'b38;
										} else {
											v395 = v440;
											break 'b38;
										}
									} else {
										v395 = v417;
										break 'b38;
									}
								} else {
									v395 = v375;
									break 'b38;
								}
							}
							v397 = ceq_r(v395, R([vdupq_n_u32(0); 1]));
							v398 = and_r(v171, v397);
							v399 = any(&v398);
							if v399 {
								v543 = lda_u32(v157, v398);
								sta_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v543, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v398, splat(1879048191u32 as u32));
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
	} else {
		return ;
	}
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bc069ec240f4d9c(cx: Cx) {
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
	i9ed987b40c6e9962(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c21a41a3eacbf8a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i949cf866e6030abe(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib65636a7936849d2(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c82e3d3c14eba47(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let mut b = bits(&v26); if b != 0 { let a = l64(v23); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 1]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = ic3769cb257134eb6(cx, fp.wrapping_add(3584), v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i35979185d866a8a7(cx, fp.wrapping_add(5120), v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = i0c6b952cbab647d9(cx, fp.wrapping_add(3584), v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = i542efe5a9675c670(cx, fp.wrapping_add(3584), v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = ib1e8ccc332db42dd(cx, fp.wrapping_add(0), v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cc8079d93f80c7b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v166: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i38b7a009ffc25c1a(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = i842aab9cff69ff0a(cx, fp.wrapping_add(14848), v98, a0, a1, a3, a5, a6, v83);
							stj_u64(v98, v106, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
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
				v86 = fla((fp as u64).wrapping_add(9728), 128);
				v87 = ibef233758586ce27(cx, fp.wrapping_add(14848), v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 1])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v38 as u64))) as *const u32, v179.0[r], v176.0[r]) }]);
										v184 = i6c2029adf23c09f0(cx, fp.wrapping_add(23040), v176, a0, v183);
										v186 = lda_u64_o(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32_o(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 1])))), v176);
										v194 = bsl_r(v176, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2da687e7f89583ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i839d0e340fc02696(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i4145d414ea34cd4f(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(2u32 as u32));
					v34 = i4145d414ea34cd4f(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(3u32 as u32));
					v35 = ie9645769e3cfc636(cx, fp.wrapping_add(8704), v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v39 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v39, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

