//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f63d62f4db8f76b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ifd787250848d4bd9(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f69abe14cc27761(cx: &Cx, fp: *mut u8, k: R<1>) {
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
	let mut v0: R<1>;
	let mut v43: u64;
	v0 = k;
	v43 = (fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fbf4fccf61dfe87(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2038aa69780055a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), [(v29.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i203b8e62e94e539f(cx: Cx) {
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
	i91ac4d9f1746fdda(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i204bd09a463c5b2c(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	icdc38db1052e23bd(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i206b5b2380f7f2af(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v43: bool;
	let mut v35: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v41: bool;
	'b3: {
		v4 = k;
		v13 = (fp as u64).wrapping_add(14336);
		i7031be93a97dc2ea(cx, fp.wrapping_add(26112), v4, a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i66e97e4abdc83e73(cx, fp.wrapping_add(26112), v4, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v4, v21, v18);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = i66e97e4abdc83e73(cx, fp.wrapping_add(26112), v4, a0, v28);
		v30 = v27.wrapping_add(12u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		if ((v31 >= v18)) {
			v43 = false;
			break 'b3;
		} else {
			v35 = 16u32.wrapping_mul(v31);
			(((v30 as u64)) as *mut u32).write_unaligned(v35);
			v37 = v27.wrapping_add(16u64);
			v38 = (((v37 as u64)) as *const u32).read_unaligned();
			(((v37 as u64)) as *mut u32).write_unaligned(((v38 ^ 1u32)));
			v41 = (v35 < v18);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i206d5e39e3030915(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = id8df326d953993b2(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2072df0f70be965b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v30: R<2>;
	let mut v49: u32;
	v0 = k;
	v10 = fla((fp as u64).wrapping_add(6656), 368);
	v11 = fla((fp as u64).wrapping_add(18432), 368);
	i2038aa69780055a3(cx, fp.wrapping_add(42496), v0, a0, a1);
	v13 = fla((fp as u64).wrapping_add(60416), 368);
	cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(60416), &v0, 368);
	cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v0, 368);
	v17 = ld_u64(((fp as u64).wrapping_add(18432).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v18 = fla((fp as u64).wrapping_add(6960), 368);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(6960)).wrapping_add(j as u64 * 368)) as *mut u8);
	v20 = fla((fp as u64).wrapping_add(6832), 368);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(6832)).wrapping_add(j as u64 * 368)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(6956), 368);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(6956)).wrapping_add(j as u64 * 368)) as *mut u8);
	(v25, v26, v27) = (v0, 0u32, v17);
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v34 = clt_r(splat(v26 as u32), a4);
				v35 = and_r(v25, v34);
				v36 = any(&v35);
				if v36 {
					v39 = fla((fp as u64).wrapping_add(6936), 368);
					v40 = (v26 as u64);
					v44 = orr_r(v27, splat64(v40.wrapping_shl(((4u32.wrapping_mul(v26) as u64)) as u32) as u64));
					stj_u64(v35, v44, |j| (((fp as u64).wrapping_add(6936)).wrapping_add(j as u64 * 368)) as *mut u8);
					v46 = bsl_w(v35, v44, v27);
					if v36 {
						v49 = v26.wrapping_add(1u32);
						(v25, v26, v27) = (v35, v49, v46);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v30 = fla((fp as u64).wrapping_add(30720), 368);
		cpyb((fp as u64).wrapping_add(30720), (fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2087ed6f51d55da6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v26: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v37: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v38: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v64: bool;
	let mut v77: bool;
	let mut v75: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = (v13 == 4294967295u32);
		if v16 {
			v26 = 0u32;
			break 'b3;
		} else {
			v19 = (fp as u64).wrapping_add(19200);
			i22c48b6107e9efa0(cx, fp.wrapping_add(22528), v0, a0, v13);
			v21 = (fp as u64).wrapping_add(31232);
			core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
			v24 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((v15 == 4294967295u32)) {
			v37 = 0u32;
			break 'b6;
		} else {
			v30 = (fp as u64).wrapping_add(19200);
			i22c48b6107e9efa0(cx, fp.wrapping_add(22528), v0, a0, v15);
			v32 = (fp as u64).wrapping_add(31232);
			core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 80);
			v35 = (((v30.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b6;
		}
	}
	'b9: {
		v38 = (v15 != 4294967295u32);
		if v38 {
			v57 = (v15 != v13);
			v60 = v57;
			break 'b9;
		} else {
			v60 = v38;
			break 'b9;
		}
	}
	'b13: {
		if v60 {
			(v40, v41) = (v15, 0u32);
			'l12: loop {
				v42 = (fp as u64).wrapping_add(7168);
				v43 = (fp as u64).wrapping_add(9728);
				i22c48b6107e9efa0(cx, fp.wrapping_add(13312), v0, a0, v40);
				v45 = (fp as u64).wrapping_add(22016);
				core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 80);
				core::ptr::copy((v43 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
				v49 = (((v43.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v50 = ib2bd8a6116df59a0(cx, fp.wrapping_add(13312), v0, v42);
				v51 = v41.wrapping_add(v50);
				v52 = any(&v0);
				if v52 {
					'b21: {
						v64 = (v49 != 4294967295u32);
						if v64 {
							v67 = (v49 != v13);
							v70 = v67;
							break 'b21;
						} else {
							v70 = v64;
							break 'b21;
						}
					}
					if v70 {
						(v40, v41) = (v49, v51);
						continue 'l12;
					} else {
						(v54, v55) = (v49, v51);
						break 'b13;
					}
				} else {
					(v54, v55) = (v49, v51);
					break 'b13;
				}
			}
		} else {
			(v54, v55) = (v15, 0u32);
			break 'b13;
		}
	}
	'b20: {
		if v16 {
			v77 = v16;
			break 'b20;
		} else {
			v75 = (v54 != v13);
			v77 = v75;
			break 'b20;
		}
	}
	'b28: {
		if v77 {
			if ((v26 > v37)) {
				v84 = v26;
				break 'b28;
			} else {
				v84 = v37;
				break 'b28;
			}
		} else {
			v82 = v37.wrapping_sub(v26).wrapping_add(v55);
			v84 = v82;
			break 'b28;
		}
	}
	v85 = (fp as u64).wrapping_add(12288);
	(((v85.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v13);
	(((v85.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v85.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v85.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v37);
	(((v85.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v84);
	(((v85.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v77 as u8));
	return ;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20daaa6d2598a831(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i7380c37d5b46f0c5(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = idd2f23515ceea869(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20e88ea87c779567(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v76: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: bool;
	let mut v71: u32;
	let mut v72: u64;
	let mut v80: R<1>;
	let mut v84: bool;
	let mut v81: bool;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v96: bool;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: bool;
	let mut v113: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v117: u32;
	let mut v119: u64;
	let mut v126: u64;
	let mut v127: i64;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v146: bool;
	let mut v215: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v219: u32;
	let mut v221: u32;
	let mut v224: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v227: u32;
	let mut v164: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v232: R<1>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v180: i64;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v239: bool;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: u64;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v277: R<1>;
	let mut v290: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v313: bool;
	let mut v349: u32;
	let mut v345: u64;
	let mut v347: u32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v351: R<1>;
	let mut v352: u32;
	let mut v353: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v354: bool;
	let mut v358: bool;
	let mut v356: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v370: u64;
	let mut v372: u32;
	let mut v373: bool;
	let mut v457: u64;
	let mut v461: u64;
	let mut v463: u64;
	let mut v467: R<1>;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v471: R<2>;
	let mut v472: i64;
	let mut v473: u64;
	let mut v475: u64;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v469: bool;
	let mut v386: bool;
	let mut v490: u32;
	let mut v486: u64;
	let mut v488: u32;
	let mut v395: u32;
	let mut v396: bool;
	let mut v388: R<1>;
	let mut v492: R<1>;
	let mut v493: u32;
	let mut v494: R<1>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v495: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v429: u32;
	let mut v431: u32;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v505: bool;
	let mut v497: R<1>;
	let mut v407: u64;
	let mut v411: u16;
	let mut v412: u32;
	let mut v414: u64;
	let mut v421: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v424: u32;
	let mut v438: u32;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v517: u64;
	let mut v519: u32;
	let mut v520: bool;
	let mut v524: u32;
	let mut v525: u32;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: u32;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v542: u32;
	let mut v543: bool;
	let mut v535: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v576: R<1>;
	let mut v554: u64;
	let mut v558: u16;
	let mut v559: u32;
	let mut v561: u64;
	let mut v568: R<1>;
	let mut v589: u32;
	let mut v584: R<2>;
	let mut v571: u32;
	let mut v578: R<2>;
	let mut v579: u32;
	let mut v585: R<2>;
	let mut v587: R<1>;
	let mut v604: u32;
	let mut v580: i64;
	let mut v582: R<2>;
	let mut v595: u32;
	let mut v598: u32;
	'b4: {
		v11 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v42 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 4294967295u32)) {
			(v45, v46) = (v42, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v47 = (fp as u64).wrapping_add(768);
					v48 = (fp as u64).wrapping_add(3328);
					i22c48b6107e9efa0(cx, fp.wrapping_add(9216), v11, a0, v45);
					v50 = (fp as u64).wrapping_add(17920);
					core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 80);
					core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 80);
					v54 = (((v48.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v56 = (((v48.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v58 = (((v48.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v60 = (((v48.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v62 = (((v48.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v64 = (((v48.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v66 = (((v48.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v68 = (((v48.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v70 = ((((v48.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
					v71 = v64.wrapping_sub(v62);
					v72 = a0.wrapping_add(184u64);
					core::ptr::copy((v47 as u64) as *const u8, (v72 as u64) as *mut u8, 80);
					if ((v71 == 0u32)) {
						v80 = v46;
						break 'b7;
					} else {
						v84 = any(&v11);
						if v84 {
							'b18: {
								if v70 {
									'b19: {
										v88 = a0.wrapping_add(304u64);
										v89 = (((v88 as u64)) as *const u32).read_unaligned();
										if ((v89 != 0u32)) {
											v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v107 = (((v54.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v99.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
											v110 = v107;
											break 'b19;
										} else {
											v110 = 0u64;
											break 'b19;
										}
									}
									if ((v110 == 0u64)) {
										v113 = add_r(v46, splat(v71 as u32));
										v80 = v113;
										break 'b7;
									} else {
										if v84 {
											v117 = (((v54.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
											v119 = (((v110 as u64)) as u64);
											v126 = v119.wrapping_add(4u64.wrapping_mul((((v117 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											v127 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v11, a0, 0u32);
											v140 = (((v54.wrapping_add(((v110.wrapping_add(((4u32.wrapping_mul(((((((((((((v127 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v117))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
											(v143, v144, v145) = (v11, splat(v140 as u32), v46);
											'l29: loop {
												v146 = any(&v143);
												if v146 {
													v149 = cne_r(v144, splat(0u32 as u32));
													v150 = and_r(v143, v149);
													v151 = any(&v150);
													if v151 {
														'b46: {
															v155 = sub_r(add_r(splat(v62 as u32), v144), splat(1u32 as u32));
															v156 = (((v88 as u64)) as *const u32).read_unaligned();
															v157 = i0a3a7da18dfd38a2(cx, fp.wrapping_add(9216), v150, a0, v47, v155, splat(v156 as u32));
															v158 = ceq_r(v157, splat((0i64 as i32) as u32));
															v159 = v158;
															v160 = and_r(v150, v159);
															v161 = any(&v160);
															if v161 {
																'b49: {
																	v164 = (fp as u64).wrapping_add(9472);
																	core::ptr::copy((v47 as u64) as *const u8, (v164 as u64) as *mut u8, 80);
																	v166 = a0.wrapping_add(352u64);
																	v167 = (((v166 as u64)) as *const u32).read_unaligned();
																	v168 = (v167 != 4294967295u32);
																	if v168 {
																		v177 = (((v166 as u64)) as *const u32).read_unaligned();
																		v178 = i75d77545775bc188(cx, fp.wrapping_add(12800), v160, v164, v155, splat(v177 as u32));
																		v180 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																		v182 = bsl_r(v160, ge64s(v178, splat64(v180 as u64)), splat(if v168 { u32::MAX } else { 0 }));
																		v185 = v182;
																		break 'b49;
																	} else {
																		v185 = splat(if v168 { u32::MAX } else { 0 });
																		break 'b49;
																	}
																}
																v187 = bsl_r(v160, ceq_r(v185, R([vdupq_n_u32(0); 1])), v158);
																v171 = v187;
																break 'b46;
															} else {
																v171 = v158;
																break 'b46;
															}
														}
														v172 = v171;
														v173 = and_r(v150, v172);
														v175 = bsl_r(v173, add_r(v145, splat(1u32 as u32)), v145);
														if v151 {
															v190 = mul_r(splat(4u32 as u32), sub_r(v144, splat(1u32 as u32)));
															v195 = ld_u32((0u64.wrapping_add((v126 as u64)).wrapping_add((v54 as u64))) as *const u8, ix_on(v150, v190), 1);
															(v143, v144, v145) = (v150, v195, v175);
															continue 'l29;
														} else {
															(v93, v94, v95) = (v15, v11, v175);
															break 'b18;
														}
													} else {
														(v93, v94, v95) = (v15, v11, v145);
														break 'b18;
													}
												} else {
													(v93, v94, v95) = (v15, v11, v145);
													break 'b18;
												}
											}
										} else {
											(v93, v94, v95) = (v11, v15, v46);
											break 'b18;
										}
									}
								} else {
									(v93, v94, v95) = (v11, v15, v46);
									break 'b18;
								}
							}
							v96 = any(&v93);
							if v96 {
								'b28: {
									v198 = a0.wrapping_add(304u64);
									v199 = (((v198 as u64)) as *const u32).read_unaligned();
									v200 = (v199 != 0u32);
									if v200 {
										v203 = ie55a25708d3aa8d7(cx, fp.wrapping_add(9216), v93, a0, v45);
										v205 = bsl_r(v93, ceq_r(v203, R([vdupq_n_u32(0); 1])), splat(if v200 { u32::MAX } else { 0 }));
										v208 = v205;
										break 'b28;
									} else {
										v208 = splat(if v200 { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v209 = v208;
								v210 = and_r(v93, v209);
								v211 = orr_r(v94, v210);
								v212 = bic_r(v93, v211);
								v213 = any(&v212);
								if v213 {
									v215 = id6058760547c932d(cx, fp.wrapping_add(9216), v212, a0, v47);
									if v215 {
										v219 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v221 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v224 = bsl_r(v212, add_r(v95, splat(v219.wrapping_sub(v221) as u32)), v95);
										v80 = v224;
										break 'b7;
									} else {
										if v213 {
											v227 = (((v198 as u64)) as *const u32).read_unaligned();
											if ((v227 == 0u32)) {
												v232 = bsl_r(v212, add_r(v95, splat(v71 as u32)), v95);
												v80 = v232;
												break 'b7;
											} else {
												if v213 {
													(v237, v238) = (v212, splat(0u32 as u32));
													'l52: loop {
														'b57: {
															v239 = any(&v237);
															if v239 {
																'b58: {
																	v247 = (((v198 as u64)) as *const u32).read_unaligned();
																	v248 = clt_r(v238, splat(v247 as u32));
																	v250 = and_r(v248, clt_r(v238, splat(v68 as u32)));
																	v251 = v250;
																	v252 = and_r(v237, v251);
																	v253 = any(&v252);
																	if v253 {
																		v258 = ld_u8((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v252, v238), 1);
																		v259 = v258;
																		v261 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v268 = bsl_r(v252, ceq_r(v259, and_r((lo::<1, 2>(shrv64(splat64(v261 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v238), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v250);
																		v271 = v268;
																		break 'b58;
																	} else {
																		v271 = v250;
																		break 'b58;
																	}
																}
																v272 = v271;
																v273 = and_r(v237, v272);
																v274 = any(&v273);
																if v274 {
																	v277 = bsl_r(v273, add_r(v238, splat(1u32 as u32)), v238);
																	(v237, v238) = (v273, v277);
																	continue 'l52;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														}
														'b64: {
															v241 = (((v198 as u64)) as *const u32).read_unaligned();
															v243 = ceq_r(v238, splat(v241 as u32));
															v244 = and_r(v212, v243);
															v245 = any(&v244);
															if v245 {
																(v287, v288, v289) = (v244, splat(v62 as u32), splat(v64 as u32));
																'l63: loop {
																	'b71: {
																		v290 = any(&v287);
																		if v290 {
																			v293 = clt_r(v288, v289);
																			v294 = and_r(v287, v293);
																			v295 = any(&v294);
																			if v295 {
																				v299 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v288, v289).0[r], vdupq_n_s32(-1))));
																				v300 = i4ec11c047a24f9e5(cx, fp.wrapping_add(9216), v294, splat64(a0 as u64), splat64(v47 as u64), v299, v238);
																				v302 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v300.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																				v303 = and_r(v294, v302);
																				v304 = bic_r(v294, v302);
																				v306 = bsl_r(v303, add_r(v299, splat(1u32 as u32)), v288);
																				v307 = bsl_r(v304, v299, v289);
																				(v287, v288, v289) = (v294, v306, v307);
																				continue 'l63;
																			} else {
																				(v310, v311, v312) = (v244, v288, splat(v64 as u32));
																				break 'b71;
																			}
																		} else {
																			(v310, v311, v312) = (v244, v288, splat(v64 as u32));
																			break 'b71;
																		}
																	}
																	'l71: loop {
																		'b79: {
																			v313 = any(&v310);
																			if v313 {
																				v321 = clt_r(v311, v312);
																				v322 = and_r(v310, v321);
																				v323 = any(&v322);
																				if v323 {
																					v327 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v311, v312).0[r], vdupq_n_s32(-1))));
																					v328 = i4ec11c047a24f9e5(cx, fp.wrapping_add(9216), v322, splat64(a0 as u64), splat64(v47 as u64), v327, v238);
																					v330 = R(core::array::from_fn::<_, 1, _>(|r| vcleq_s32(vreinterpretq_s32_u32(v328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																					v331 = and_r(v322, v330);
																					v332 = bic_r(v322, v330);
																					v334 = bsl_r(v331, add_r(v327, splat(1u32 as u32)), v311);
																					v335 = bsl_r(v332, v327, v312);
																					(v310, v311, v312) = (v322, v334, v335);
																					continue 'l71;
																				} else {
																					break 'b79;
																				}
																			} else {
																				break 'b79;
																			}
																		}
																		v317 = bsl_r(v244, add_r(v95, sub_r(v311, v288)), v95);
																		v318 = orr_r(v211, v244);
																		(v282, v283) = (v318, v317);
																		break 'b64;
																	}
																}
															} else {
																(v282, v283) = (v211, v95);
																break 'b64;
															}
														}
														v284 = bic_r(v212, v282);
														v285 = any(&v284);
														if v285 {
															'b76: {
																v338 = (fp as u64).wrapping_add(9216);
																core::ptr::copy((v47 as u64) as *const u8, (v338 as u64) as *mut u8, 80);
																v340 = (fp as u64).wrapping_add(9280);
																v341 = ((((v340 as u64)) as *const u8).read_unaligned() != 0);
																if v341 {
																	v349 = 0u32;
																	break 'b76;
																} else {
																	v345 = (((v338 as u64)) as *const u64).read_unaligned();
																	v347 = (((v345.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v349 = v347;
																	break 'b76;
																}
															}
															(v351, v352, v353) = (v284, 0u32, splat(4294967295u32 as u32));
															'l80: loop {
																'b85: {
																	v354 = any(&v351);
																	if v354 {
																		'b86: {
																			v358 = (v352 < v349);
																			if v358 {
																				v362 = bsl_r(v351, ceq_r(v353, splat(4294967295u32 as u32)), splat(if v358 { u32::MAX } else { 0 }));
																				v365 = v362;
																				break 'b86;
																			} else {
																				v365 = splat(if v358 { u32::MAX } else { 0 });
																				break 'b86;
																			}
																		}
																		v366 = v365;
																		v367 = and_r(v351, v366);
																		v368 = any(&v367);
																		if v368 {
																			'b98: {
																				v370 = i5a998ee151fdff86(cx, fp.wrapping_add(9216), v367, v47, v352);
																				v372 = (((v370.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																				v373 = (v372 == 2u32);
																				if v373 {
																					v377 = (((v370.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																					v378 = (((v198 as u64)) as *const u32).read_unaligned();
																					v380 = bsl_r(v367, splat(if ((v377 >= v378)) { u32::MAX } else { 0 }), splat(if v373 { u32::MAX } else { 0 }));
																					(v383, v384, v385) = (v367, 0u32, v380);
																					break 'b98;
																				} else {
																					(v383, v384, v385) = (v367, 0u32, splat(if v373 { u32::MAX } else { 0 }));
																					break 'b98;
																				}
																			}
																			'l98: loop {
																				'b106: {
																					v386 = any(&v383);
																					if v386 {
																						'b108: {
																							v395 = (((v198 as u64)) as *const u32).read_unaligned();
																							v396 = (v384 < v395);
																							if v396 {
																								v399 = bsl_r(v383, v385, splat(if v396 { u32::MAX } else { 0 }));
																								v402 = v399;
																								break 'b108;
																							} else {
																								v402 = splat(if v396 { u32::MAX } else { 0 });
																								break 'b108;
																							}
																						}
																						v403 = v402;
																						v404 = and_r(v383, v403);
																						v405 = any(&v404);
																						if v405 {
																							v407 = v370.wrapping_add(8u64);
																							v411 = (((v407.wrapping_add(((2u32.wrapping_mul(v384) as u64))) as u64)) as *const u16).read_unaligned();
																							v412 = (v411 as u32);
																							v414 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																							v421 = bsl_r(v404, splat(if ((v412 == ((((v414.wrapping_shr(((4u32.wrapping_mul(v384) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v385);
																							if v405 {
																								v424 = v384.wrapping_add(1u32);
																								(v383, v384, v385) = (v404, v424, v421);
																								continue 'l98;
																							} else {
																								v388 = v421;
																								break 'b106;
																							}
																						} else {
																							v388 = v385;
																							break 'b106;
																						}
																					} else {
																						v388 = v385;
																						break 'b106;
																					}
																				}
																				'b115: {
																					v390 = ceq_r(v388, R([vdupq_n_u32(0); 1]));
																					v391 = and_r(v367, v390);
																					v392 = bic_r(v367, v391);
																					v393 = any(&v392);
																					if v393 {
																						icc1a74804806aab6(cx, fp.wrapping_add(9216), v392, a0, v370);
																						v429 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																						v431 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																						v433 = bsl_r(v392, splat(v429.wrapping_sub(v431) as u32), v353);
																						v436 = v433;
																						break 'b115;
																					} else {
																						v436 = v353;
																						break 'b115;
																					}
																				}
																				if v368 {
																					v438 = v352.wrapping_add(1u32);
																					(v351, v352, v353) = (v367, v438, v436);
																					continue 'l80;
																				} else {
																					v356 = v436;
																					break 'b85;
																				}
																			}
																		} else {
																			v356 = v353;
																			break 'b85;
																		}
																	} else {
																		v356 = v353;
																		break 'b85;
																	}
																}
																if v285 {
																	'b97: {
																		v441 = ceq_r(v356, splat(4294967295u32 as u32));
																		v442 = v441;
																		v443 = and_r(v284, v442);
																		v444 = (((base_on(&v443, (v198 as u64)) as u64)) as *const u32).read_unaligned();
																		v446 = and_r(v441, splat(if ((v444 == 1u32)) { u32::MAX } else { 0 }));
																		v448 = and_r(v446, splat(if ((v58 != 0u64)) { u32::MAX } else { 0 }));
																		v451 = and_r(v448, splat(if ((v60 != 2u32)) { u32::MAX } else { 0 }));
																		v452 = and_r(v284, v451);
																		v453 = any(&v452);
																		if v453 {
																			v457 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v461 = i24d4a0b2da88f062(cx, fp.wrapping_add(9216), v452, v58, ((((v457.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			v463 = (((v461 as u64)) as u64);
																			if ((v463 != 0u64)) {
																				v471 = fla((fp as u64).wrapping_add(7168), 8);
																				v472 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v452, a0, 0u32);
																				v473 = (fp as u64).wrapping_add(7424);
																				ic4a9766e575e5375(cx, fp.wrapping_add(9216), v452, v463, v472);
																				v475 = (fp as u64).wrapping_add(10752);
																				core::ptr::copy((v475 as u64) as *const u8, (v473 as u64) as *mut u8, 8);
																				cpy(at((fp as u64).wrapping_add(7168), iota(0), 8), [(v473 as u64); 8], &v452, 8);
																				v478 = fla((fp as u64).wrapping_add(7172), 8);
																				v479 = ld_u32(((fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																				v480 = ld_u32(((fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																				v482 = bsl_r(v452, sub_r(v479, v480), v356);
																				v467 = v482;
																				break 'b97;
																			} else {
																				v467 = v356;
																				break 'b97;
																			}
																		} else {
																			v467 = v356;
																			break 'b97;
																		}
																	}
																	'b103: {
																		core::ptr::copy((v47 as u64) as *const u8, (v338 as u64) as *mut u8, 80);
																		v469 = ((((v340 as u64)) as *const u8).read_unaligned() != 0);
																		if v469 {
																			v490 = 0u32;
																			break 'b103;
																		} else {
																			v486 = (((v338 as u64)) as *const u64).read_unaligned();
																			v488 = (((v486.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																			v490 = v488;
																			break 'b103;
																		}
																	}
																	(v492, v493, v494) = (v284, 0u32, v467);
																	'l107: loop {
																		'b118: {
																			v495 = any(&v492);
																			if v495 {
																				'b123: {
																					v505 = (v493 < v490);
																					if v505 {
																						v509 = bsl_r(v492, ceq_r(v494, splat(4294967295u32 as u32)), splat(if v505 { u32::MAX } else { 0 }));
																						v512 = v509;
																						break 'b123;
																					} else {
																						v512 = splat(if v505 { u32::MAX } else { 0 });
																						break 'b123;
																					}
																				}
																				v513 = v512;
																				v514 = and_r(v492, v513);
																				v515 = any(&v514);
																				if v515 {
																					'b128: {
																						v517 = i5a998ee151fdff86(cx, fp.wrapping_add(9216), v514, v47, v493);
																						v519 = (((v517.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																						v520 = (v519 == 0u32);
																						if v520 {
																							v524 = (((v517.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																							v525 = (((v198 as u64)) as *const u32).read_unaligned();
																							v527 = bsl_r(v514, splat(if ((v524 == v525)) { u32::MAX } else { 0 }), splat(if v520 { u32::MAX } else { 0 }));
																							(v530, v531, v532) = (v514, 0u32, v527);
																							break 'b128;
																						} else {
																							(v530, v531, v532) = (v514, 0u32, splat(if v520 { u32::MAX } else { 0 }));
																							break 'b128;
																						}
																					}
																					'l128: loop {
																						'b133: {
																							v533 = any(&v530);
																							if v533 {
																								'b134: {
																									v542 = (((v198 as u64)) as *const u32).read_unaligned();
																									v543 = (v531 < v542);
																									if v543 {
																										v546 = bsl_r(v530, v532, splat(if v543 { u32::MAX } else { 0 }));
																										v549 = v546;
																										break 'b134;
																									} else {
																										v549 = splat(if v543 { u32::MAX } else { 0 });
																										break 'b134;
																									}
																								}
																								v550 = v549;
																								v551 = and_r(v530, v550);
																								v552 = any(&v551);
																								if v552 {
																									v554 = v517.wrapping_add(8u64);
																									v558 = (((v554.wrapping_add(((2u32.wrapping_mul(v531) as u64))) as u64)) as *const u16).read_unaligned();
																									v559 = (v558 as u32);
																									v561 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																									v568 = bsl_r(v551, splat(if ((v559 == ((((v561.wrapping_shr(((4u32.wrapping_mul(v531) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v532);
																									if v552 {
																										v571 = v531.wrapping_add(1u32);
																										(v530, v531, v532) = (v551, v571, v568);
																										continue 'l128;
																									} else {
																										v535 = v568;
																										break 'b133;
																									}
																								} else {
																									v535 = v532;
																									break 'b133;
																								}
																							} else {
																								v535 = v532;
																								break 'b133;
																							}
																						}
																						'b141: {
																							v537 = ceq_r(v535, R([vdupq_n_u32(0); 1]));
																							v538 = and_r(v514, v537);
																							v539 = bic_r(v514, v538);
																							v540 = any(&v539);
																							if v540 {
																								'b146: {
																									if v540 {
																										v589 = (((v198 as u64)) as *const u32).read_unaligned();
																										if ((0u32 < v589)) {
																											(v578, v579) = (splat64(2611923443488327891u64 as u64), 0u32);
																											'l149: loop {
																												v580 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v539, a0, v579);
																												v582 = iec64524e18085ff0(cx, fp.wrapping_add(9216), v539, splat64(v54 as u64), 0u32, v578, splat64(((v580 as u64)) as u64));
																												if v540 {
																													v595 = v579.wrapping_add(1u32);
																													if v540 {
																														v598 = (((v198 as u64)) as *const u32).read_unaligned();
																														if ((v595 < v598)) {
																															(v578, v579) = (v582, v595);
																															continue 'l149;
																														} else {
																															v584 = v582;
																															break 'b146;
																														}
																													} else {
																														v584 = v582;
																														break 'b146;
																													}
																												} else {
																													v584 = v582;
																													break 'b146;
																												}
																											}
																										} else {
																											v584 = splat64(2611923443488327891u64 as u64);
																											break 'b146;
																										}
																									} else {
																										v584 = splat64(2611923443488327891u64 as u64);
																										break 'b146;
																									}
																								}
																								v585 = ie865447bb3cb2d7d(cx, fp.wrapping_add(9216), v539, splat64(v54 as u64), 0u32, v493, v584);
																								v587 = bsl_r(v539, (lo::<1, 2>(v585)), v494);
																								v576 = v587;
																								break 'b141;
																							} else {
																								v576 = v494;
																								break 'b141;
																							}
																						}
																						if v515 {
																							v604 = v493.wrapping_add(1u32);
																							(v492, v493, v494) = (v514, v604, v576);
																							continue 'l107;
																						} else {
																							v497 = v576;
																							break 'b118;
																						}
																					}
																				} else {
																					v497 = v494;
																					break 'b118;
																				}
																			} else {
																				v497 = v494;
																				break 'b118;
																			}
																		}
																		v499 = ceq_r(v497, splat(4294967295u32 as u32));
																		v500 = bic_r(v284, v499);
																		v503 = bsl_r(v284, add_r(v283, bsl_r(v500, v497, splat(v71 as u32))), v283);
																		v80 = v503;
																		break 'b7;
																	}
																} else {
																	v80 = v283;
																	break 'b7;
																}
															}
														} else {
															v80 = v283;
															break 'b7;
														}
													}
												} else {
													v80 = v95;
													break 'b7;
												}
											}
										} else {
											v80 = v95;
											break 'b7;
										}
									}
								} else {
									v80 = v95;
									break 'b7;
								}
							} else {
								v80 = v95;
								break 'b7;
							}
						} else {
							v80 = v46;
							break 'b7;
						}
					}
				}
				v81 = any(&v11);
				if v81 {
					if ((v66 != 4294967295u32)) {
						(v45, v46) = (v66, v80);
						continue 'l3;
					} else {
						v76 = v80;
						break 'b4;
					}
				} else {
					v76 = v80;
					break 'b4;
				}
			}
		} else {
			v76 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v76;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2173fd8670a20b58(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v45: R<1>;
	v0 = k;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u64(v14, v0);
	v21 = lda_u32_o(add64(v15, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v23 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
	v24 = ceq_r(v23, splat(2u32 as u32));
	v25 = v24;
	v26 = and_r(v0, v25);
	v28 = lda_u32(add64(a0, splat64(44u64 as u64)), v26);
	v30 = and_r(v24, ceq_r(v28, splat(1u32 as u32)));
	v31 = v30;
	v32 = and_r(v0, v31);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v32);
	v37 = and_r(v30, cne_r(v34, splat(0u32 as u32)));
	v38 = and_r(v0, v37);
	v39 = bic_r(v0, v37);
	v40 = lda_u64(v14, v38);
	v45 = lda_u32_o(add64(v40, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v38);
	return sub_r(v21, bsl_r(v39, splat(0u32 as u32), v45));
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21779520c600d058(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v9: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v113: R<1>;
	let mut v110: u32;
	let mut v111: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u32;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v130: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v127: R<1>;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v170: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v171: u32;
	let mut v189: R<1>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(30208), v9);
	v64 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v9, a29);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v9, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v87 = a29.wrapping_sub(v71);
			v89 = ceq_r(a30, splat(0u32 as u32));
			v90 = and_r(v9, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v93 = a27.wrapping_add(0u64);
					v98 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = (v87 >= v98);
					if v99 {
						v113 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v110 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v111 = (v110 != 0u32);
							if v111 {
								v126 = splat(if v111 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v122 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v124 = bsl_r(v90, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
								v126 = v124;
								break 'b13;
							}
						}
						v127 = bsl_r(v90, v126, splat(if v99 { u32::MAX } else { 0 }));
						v113 = v127;
						break 'b8;
					}
				}
				v114 = v113;
				v115 = bic_r(v90, v114);
				v117 = (words1(bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)))[first(&v90) & 7] as u32);
				(((v93 as u64)) as *mut u32).write_unaligned(v117);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v104 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v105 = (v104 != 0u32);
		if v105 {
			return ;
		} else {
			'b16: {
				v130 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v78 as u64) as *const u8, (v130 as u64) as *mut u8, 144);
				v132 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
				v135 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i66e97e4abdc83e73(cx, fp.wrapping_add(36864), v9, v132, v135);
				v137 = (((v78 as u64)) as *const u64).read_unaligned();
				v139 = v136.wrapping_add(((v137 as u64)));
				v141 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i66e97e4abdc83e73(cx, fp.wrapping_add(30208), v9, v61, v141);
				v144 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = i66e97e4abdc83e73(cx, fp.wrapping_add(30208), v9, v61, v144);
				v147 = (((v139.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v147 < v149)) {
					v154 = v147;
					break 'b16;
				} else {
					v154 = v149;
					break 'b16;
				}
			}
			'b19: {
				v156 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v158 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v156 < v158)) {
					v163 = v156;
					break 'b19;
				} else {
					v163 = v158;
					break 'b19;
				}
			}
			(v165, v166, v167) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v168 = any(&v165);
					if v168 {
						v174 = clt_r(v166, splat(v154 as u32));
						v175 = and_r(v165, v174);
						v176 = any(&v175);
						if v176 {
							v179 = (fp as u64).wrapping_add(21000);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = idccf4e7a42c2376d(cx, fp.wrapping_add(30208), v175, v61, v142, v145, splat(v163 as u32), v180, v166);
							v182 = v181;
							v183 = bic_r(v175, v182);
							v186 = bsl_r(v175, add_r(v167, bsl_r(v183, splat(0u32 as u32), splat(1u32 as u32))), v167);
							if v176 {
								v189 = add_r(v166, splat(a31 as u32));
								(v165, v166, v167) = (v175, v189, v186);
								continue 'l20;
							} else {
								v170 = v186;
								break 'b25;
							}
						} else {
							v170 = v167;
							break 'b25;
						}
					} else {
						v170 = v167;
						break 'b25;
					}
				}
				'b30: {
					v171 = ia43636c3b758e0e4(cx, fp.wrapping_add(30208), v9, v170, a30, a31, a27);
					if v91 {
						v192 = a28.wrapping_add(0u64);
						v193 = i30699617d0fb6e4e(cx, fp.wrapping_add(30208), v90, v145, v171);
						(((v192 as u64)) as *mut u32).write_unaligned(v193);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v199 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v154)) {
					(v202, v203) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v204 = add_r(splat(v202 as u32), a30);
							v205 = clt_r(v204, splat(v154 as u32));
							v206 = v205;
							v207 = and_r(v9, v206);
							v208 = any(&v207);
							if v208 {
								v212 = (fp as u64).wrapping_add(21000);
								v213 = (((v212 as u64)) as *const u32).read_unaligned();
								v214 = i544df51fc5967ab4(cx, fp.wrapping_add(30208), v207, v61, v142, v145, v163, v213, v204);
								v215 = bsl_r(v207, v214, v205);
								v218 = v215;
								break 'b36;
							} else {
								v218 = v205;
								break 'b36;
							}
						}
						'b41: {
							v219 = v218;
							v220 = bic_r(v9, v219);
							v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
							v222 = fla((fp as u64).wrapping_add(28416), 8);
							v223 = fla((fp as u64).wrapping_add(28672), 8);
							i2ee68e75e51aa43e(cx, fp.wrapping_add(30208), v9, v221, a30, a31, a27);
							v225 = fla((fp as u64).wrapping_add(33280), 8);
							cpyb((fp as u64).wrapping_add(28672), (fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(28672), &v9, 8);
							v228 = cne_r(v221, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v199 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v199 as u32), v203);
									v236 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v235, v236);
									if v233 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v232, v245), 1);
											i5226601468a40f67(cx, fp.wrapping_add(30208), v232, v145, v237, splat(v241 as u32), v248);
											if v233 {
												v255 = v241.wrapping_add(1u32);
												if v233 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = ie250cbed1a946b99(cx, fp.wrapping_add(30208), v232, v139, v204, v263);
											i5226601468a40f67(cx, fp.wrapping_add(30208), v232, v145, v237, splat(v264 as u32), v265);
											if v233 {
												v280 = v263.wrapping_add(1u32);
												if v233 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words1(v270); stj_u32(v232, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								iebc4976471a39a9a(cx, fp.wrapping_add(31744), v232, v145, v237, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v208 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204)), splat(32u32 as u32));
								v292 = add64(splat64(v142 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
								v293 = bic_r(v207, v231);
								{ let i = words1(v290); stj_u32(v207, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v203, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v202.wrapping_add(a31);
							if v301 {
								if ((v303 < v154)) {
									(v202, v203) = (v303, v300);
									continue 'l33;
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
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21c59d4f401b21fa(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v187: u64;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: u64;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: u32;
	let mut v177: u32;
	let mut v181: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(37376), v10);
	v59 = (fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(37376), v10, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(37376), v10, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v10, v103);
			v105 = bic_r(v10, v104);
			v106 = any(&v105);
			if v106 {
				'b13: {
					v108 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v105.0[r], v.0[r], o)); } }
					v110 = fla((fp as u64).wrapping_add(19968), 296);
					v111 = fla((fp as u64).wrapping_add(29440), 4);
					v187 = (fp as u64).wrapping_add(29440);
					v112 = ife9152707751adbc(cx, fp.wrapping_add(37376), v105, splat64(v56 as u64), v70, v73, v96, v110, v187);
					v113 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v105, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v105, 36);
					stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v117 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v105, 36);
					stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v120 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v105, 72);
					stj_u64(v105, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v123 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v105, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v125 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v105, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v127 = i73dbd3538c1b58e6(cx, fp.wrapping_add(37376), v105, v110, v113, v112, v108);
					v129 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = i66e97e4abdc83e73(cx, fp.wrapping_add(37376), v105, v56, v129);
					v131 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v131 as u64) as *mut u8, 176);
					v133 = (((v73 as u64)) as *const u64).read_unaligned();
					v135 = i66e97e4abdc83e73(cx, fp.wrapping_add(44032), v105, v131, ((v133 as u32)));
					v137 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v138 = i66e97e4abdc83e73(cx, fp.wrapping_add(37376), v105, v56, v137);
					v140 = (((v135.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v141 = (v140 as u32);
					if v106 {
						v144 = 0u32;
						'l12: loop {
							v147 = 436u32.wrapping_add(4u32.wrapping_mul(v141.wrapping_add(1u32)));
							v151 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v96), splat(v144 as u32))));
							v153 = add64(splat64(v130 as u64), cat_w(v151, R([vdupq_n_u32(0); 1])));
							v155 = ((v144 as u64)).wrapping_mul(4u64);
							v157 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v155 as u64))) as *const u8, iota(0), 152);
							{ let i = words1(v151); stj_u32(v105, v157, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v106 {
								v167 = v144.wrapping_add(1u32);
								if v106 {
									if ((v167 < 9u32)) {
										v144 = v167;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v161 = cne_r(v127, splat(4294967295u32 as u32));
				v162 = and_r(v105, v161);
				v163 = any(&v162);
				if v163 {
					v177 = 436u32.wrapping_add(4u32.wrapping_mul(v141.wrapping_add(1u32)));
					v181 = add_r(splat(v177 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v96), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v181, 1, v162, splat(4294967295u32 as u32));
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

