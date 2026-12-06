//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6354ca10439a53f3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v123: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v199: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(40960), v5);
	v60 = (fp as u64).wrapping_add(57856);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(40960), v5, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(40960), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = fla((fp as u64).wrapping_add(27904), 216);
			i32d713b5d5dc8157(cx, fp.wrapping_add(40960), v5, v57, v71, v74, true);
			v128 = fla((fp as u64).wrapping_add(60928), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(60928), &v5, 216);
			v131 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v132 = v71.wrapping_add(4u64);
			v133 = (((v132 as u64)) as *const u32).read_unaligned();
			v134 = if4efe24dd03617c6(cx, fp.wrapping_add(40960), v5, v57, v133);
			v135 = fla((fp as u64).wrapping_add(36864), 64);
			i509e0dfa102905f4(cx, fp.wrapping_add(40960), v5, v134, v131);
			v137 = fla((fp as u64).wrapping_add(44032), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(44032), &v5, 64);
			v140 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v142 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v147 = (((v132 as u64)) as *const u32).read_unaligned();
			v148 = if4efe24dd03617c6(cx, fp.wrapping_add(40960), v5, v57, v147);
			(v150, v151, v152) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v155 = add_r(splat(v83.wrapping_mul(64u32).wrapping_add(v150) as u32), a30);
					v157 = clt_r(add_r(splat(v150 as u32), a30), splat(64u32 as u32));
					v160 = and_r(v157, clt_r(v155, v131));
					v161 = and_r(v5, v160);
					v162 = bic_r(v5, v160);
					v167 = lda_u32(add64(v140, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v161);
					v168 = bsl_r(v162, splat((0i64 as i32) as u32), v167);
					v170 = cne_r(v168, splat((0i64 as i32) as u32));
					v171 = bic_r(v5, v170);
					v173 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(40960), v5, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v174 = v151.wrapping_add(v173);
					v176 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v168.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v177 = bic_r(v5, v176);
					v179 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(40960), v5, bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v180 = v152.wrapping_add(v179);
					v181 = any(&v5);
					if v181 {
						v184 = v150.wrapping_add(a31);
						if v181 {
							if ((v184 < 64u32)) {
								(v150, v151, v152) = (v184, v174, v180);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v87 {
					v192 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v86) as u64 * 64)) as *const u64).read_unaligned();
					v193 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					v194 = 4u32.wrapping_mul(v83);
					(((v192.wrapping_add(((v193.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v174);
					v199 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					(((v192.wrapping_add(((v199.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i635ce7eaf7acd6ad(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = iae5209cdf4b927cb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i636b8d1e7880de33(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i8a5dc75d5b38860b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_new_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6406a53251384c26(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v19: R<2>;
	let mut v25: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v10 = i340c39880bf5be17(cx, fp.wrapping_add(13312), v0, a0, a1, a3, a4);
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = i99d1b2a24a9ebdd7(cx, fp.wrapping_add(13312), v13, a0, a1, a2);
			(v21, v22, v23, v24) = (v13, 0u32, splat(4294967295u32 as u32), v12);
			'l3: loop {
				'b9: {
					v25 = any(&v21);
					if v25 {
						v33 = clt_r(splat(v22 as u32), v16);
						v34 = and_r(v21, v33);
						v35 = any(&v34);
						if v35 {
							v38 = fla((fp as u64).wrapping_add(12288), 8);
							v39 = lda_u64(a1, v34);
							v40 = add64(a1, splat64(72u64 as u64));
							v41 = lda_u64(a1, v34);
							v42 = ifda4457dd0d1dc83(cx, fp.wrapping_add(25600), v34, a0, v41, v40, a2);
							v43 = i19a2c859af025e7e(cx, fp.wrapping_add(25600), v34, a0, v39, v40, v42, splat(v22 as u32), v38);
							v44 = ceq_r(v43, splat(1u32 as u32));
							v45 = v44;
							v46 = and_r(v34, v45);
							v47 = ld64n((fp as u64).wrapping_add(12288) as u64);
							v50 = and_r(v44, eq64(v47, a3));
							v51 = and_r(v34, v50);
							v52 = bsl_r(v51, splat(v22 as u32), v23);
							v53 = orr_r(v24, v51);
							v54 = bic_r(v34, v53);
							v55 = any(&v54);
							if v55 {
								v58 = v22.wrapping_add(1u32);
								(v21, v22, v23, v24) = (v54, v58, v52, v53);
								continue 'l3;
							} else {
								(v27, v28) = (v53, v52);
								break 'b9;
							}
						} else {
							(v27, v28) = (v24, v23);
							break 'b9;
						}
					} else {
						(v27, v28) = (v24, v23);
						break 'b9;
					}
				}
				v29 = bic_r(v13, v27);
				v30 = bsl_r(v29, splat(4294967295u32 as u32), v28);
				v19 = v30;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `pl_fold`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i640a5372d45744b3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<4>;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v152: R<4>;
	let mut v308: R<2>;
	let mut v309: u32;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v310: bool;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v208: R<4>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v331: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v224: bool;
	let mut v212: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v339: u32;
	let mut v342: R<2>;
	let mut v346: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v226: R<2>;
	let mut v305: u32;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v594: u64;
	let mut v244: R<4>;
	let mut v595: u64;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v368: R<2>;
	let mut v260: u32;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v268: u32;
	let mut v371: R<4>;
	let mut v596: u64;
	let mut v372: R<4>;
	let mut v597: u64;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v369: bool;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v280: R<4>;
	let mut v390: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v452: R<2>;
	let mut v281: R<4>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<4>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v395: bool;
	let mut v454: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v480: R<2>;
	let mut v481: u32;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v397: R<2>;
	let mut v484: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v506: R<2>;
	let mut v507: u32;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v429: R<2>;
	let mut v430: u32;
	let mut v431: R<4>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v527: R<4>;
	let mut v529: R<4>;
	let mut v532: R<4>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v572: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: u32;
	let mut v583: R<4>;
	let mut v585: R<2>;
	let mut v588: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v441: R<2>;
	let mut v589: R<2>;
	v10 = k;
	v50 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v52 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v10);
	v57 = lda_u32_o(add64(a1, cat_w(add_r(v52, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v10);
	v58 = add_r(v50, splat(416u32 as u32));
	v60 = add64(splat64(a3 as u64), cat_w(v58, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v58); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v65 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v69 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v73 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v77 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v78 = ceq_r(v69, splat(0u32 as u32));
	v80 = orr_r(v78, ceq_r(v69, splat(5u32 as u32)));
	v82 = orr_r(v80, ceq_r(v69, splat(6u32 as u32)));
	v83 = v82;
	v84 = bic_r(v10, v83);
	v90 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v73)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v84);
	v93 = orr_r(v82, cne_r(v90, splat(0u32 as u32)));
	v94 = and_r(v10, v93);
	v95 = bic_r(v10, v94);
	v96 = any(&v95);
	if v96 {
		'b5: {
			v98 = fla((fp as u64).wrapping_add(9472), 128);
			v99 = fla((fp as u64).wrapping_add(13568), 128);
			v100 = (l64(a0)[first(&v95) & 7] as u64);
			v102 = eq64(a0, splat64(v100 as u64));
			v103 = bic_r(v95, v102);
			v104 = (l64(a1)[first(&v95) & 7] as u64);
			v106 = eq64(a1, splat64(v104 as u64));
			v107 = bic_r(v95, v106);
			v108 = orr_r(v103, v107);
			v109 = any(&v108);
			if v109 {
				i6f817f294305b066(cx, fp.wrapping_add(22016), v95, a0, a1, splat64(a2 as u64), splat64(a3 as u64), a4, v57);
				v113 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			} else {
				if72cdb8e5c4971d4(cx, fp.wrapping_add(22016), v95, v100, v104, a2, a3, a4, v57);
				v117 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(13568), &v95, 128);
		v122 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 128);
		v124 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v126 = ceq_r(v124, splat(0u32 as u32));
		v127 = and_r(v95, v126);
		v128 = orr_r(v94, v127);
		v129 = bic_r(v95, v128);
		v130 = any(&v129);
		if v130 {
			v132 = add_r(v50, splat(424u32 as u32));
			v133 = add_r(v132, splat(0u32 as u32));
			v136 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v133), 1);
			v138 = ne64(cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
			v139 = add_r(v132, splat(4u32 as u32));
			v142 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v139), 1);
			v143 = add_r(v57, splat(48u32 as u32));
			(v146, v147, v148, v149) = (v129, 0u32, splat64(0u64 as u64), v143);
			'l8: loop {
				'b13: {
					v150 = any(&v146);
					if v150 {
						v154 = clt_r(splat(v147 as u32), v77);
						v155 = (v147 < 64u32);
						v157 = and_r(v154, splat(if v155 { u32::MAX } else { 0 }));
						v158 = and_r(v146, v157);
						v159 = any(&v158);
						if v159 {
							'b17: {
								if v155 {
									v164 = 4u32.wrapping_mul(v147);
									v165 = add_r(v132, splat(v164 as u32));
									v168 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v165), 1);
									v169 = cat_w(v168, R([vdupq_n_u32(0); 2]));
									v172 = v169;
									break 'b17;
								} else {
									v172 = splat64(0u64 as u64);
									break 'b17;
								}
							}
							'b26: {
								v173 = add_r(v50, splat(680u32 as u32));
								v174 = 4u32.wrapping_mul(v147);
								v175 = add_r(v173, splat(v174 as u32));
								v178 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v175), 1);
								v179 = cat_w(v178, R([vdupq_n_u32(0); 2]));
								v181 = lt64(splat64(0u64 as u64), v172);
								v182 = and_r(v158, v181);
								v183 = any(&v182);
								if v183 {
									v185 = add64(v172, v179);
									v187 = v148;
									v188 = add64(v187, v185);
									v190 = lt64(v188, v187);
									v191 = bic_r(v182, v190);
									v193 = bsl_w(v182, bsl_w(v191, v188, splat64(18446744073709551615u64 as u64)), v148);
									v197 = lda_u32(add64(a1, cat_w(add_r(v149, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
									v199 = sx64(v197);
									v203 = lda_u32(add64(a1, cat_w(add_r(v149, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
									v205 = sx64(v203);
									(v221, v222, v223) = (v182, 0u32, splat(4294967295u32 as u32));
									'l25: loop {
										'b38: {
											v224 = any(&v221);
											if v224 {
												v233 = clt_r(splat(v222 as u32), v122);
												v236 = and_r(v233, ceq_r(v223, splat(4294967295u32 as u32)));
												v237 = and_r(v221, v236);
												v238 = any(&v237);
												if v238 {
													v241 = add64(v98, splat64(72u64 as u64));
													v242 = ifda4457dd0d1dc83(cx, fp.wrapping_add(22016), v237, a0, a1, v241, splat(v222 as u32));
													v243 = fla((fp as u64).wrapping_add(20480), 4);
													v594 = (fp as u64).wrapping_add(20480);
													v244 = fla((fp as u64).wrapping_add(20736), 4);
													v595 = (fp as u64).wrapping_add(20736);
													i08a894e2a38de81c(cx, fp.wrapping_add(22016), v237, a0, a1, v241, v242, v594, v595);
													v246 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													v247 = eq64(v246, v199);
													v248 = v247;
													v249 = and_r(v237, v248);
													v250 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													v253 = and_r(v247, eq64(v250, v205));
													v254 = and_r(v237, v253);
													v255 = bsl_r(v254, splat(v222 as u32), v223);
													v256 = bic_r(v237, v128);
													v257 = any(&v256);
													if v257 {
														v260 = v222.wrapping_add(1u32);
														(v221, v222, v223) = (v256, v260, v255);
														continue 'l25;
													} else {
														v226 = v255;
														break 'b38;
													}
												} else {
													v226 = v223;
													break 'b38;
												}
											} else {
												v226 = v223;
												break 'b38;
											}
										}
										v227 = bic_r(v182, v128);
										v229 = cne_r(v226, splat(4294967295u32 as u32));
										v230 = and_r(v227, v229);
										v231 = any(&v230);
										if v231 {
											'b53: {
												v263 = add_r(v50, splat(936u32 as u32));
												v265 = add_r(v263, mul_r(splat(8u32 as u32), v226));
												v267 = add64(splat64(a3 as u64), cat_w(v265, R([vdupq_n_u32(0); 2])));
												v268 = v147.wrapping_add(1u32);
												if ((v268 < 64u32)) {
													v272 = 4u32.wrapping_mul(v268);
													v273 = add_r(v132, splat(v272 as u32));
													v276 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v230, v273), 1);
													v277 = cat_w(v276, R([vdupq_n_u32(0); 2]));
													v280 = v277;
													break 'b53;
												} else {
													v280 = splat64(0u64 as u64);
													break 'b53;
												}
											}
											v281 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(22016), v230, v280, 65536u64);
											{ let i = words2(v265); stj_u64(v230, bsl_w(v230, { let w0 = l64(v281); let w1 = l64(v172); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v284 = add_r(v50, splat(1448u32 as u32));
											v286 = add_r(v284, mul_r(splat(4u32 as u32), v226));
											v288 = add64(splat64(a3 as u64), cat_w(v286, R([vdupq_n_u32(0); 2])));
											v292 = lda_u32(add64(a1, cat_w(add_r(v149, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v230);
											v296 = lda_u32(add64(a1, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v230);
											v299 = cne_r(and_r(v296, splat(234881024u32 as u32)), splat(0u32 as u32));
											v300 = bic_r(v230, v299);
											{ let i = words2(v286); stj_u32(v230, orr_r(v292, bsl_r(v300, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v208 = v193;
											break 'b26;
										} else {
											v208 = v193;
											break 'b26;
										}
									}
								} else {
									v208 = v148;
									break 'b26;
								}
							}
							v212 = lda_u32(add64(a1, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v158);
							v217 = bsl_r(v158, add_r(v149, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v212)))), v149);
							v218 = bic_r(v158, v128);
							v219 = any(&v218);
							if v219 {
								v305 = v147.wrapping_add(1u32);
								(v146, v147, v148, v149) = (v218, v305, v208, v217);
								continue 'l8;
							} else {
								v152 = v208;
								break 'b13;
							}
						} else {
							v152 = v148;
							break 'b13;
						}
					} else {
						v152 = v148;
						break 'b13;
					}
				}
				(v308, v309) = (v129, 0u32);
				'l16: loop {
					'b24: {
						v310 = any(&v308);
						if v310 {
							v317 = clt_r(splat(v309 as u32), add_r(v77, splat(1u32 as u32)));
							v320 = and_r(v317, splat(if ((v309 < 64u32)) { u32::MAX } else { 0 }));
							v321 = and_r(v308, v320);
							v322 = any(&v321);
							if v322 {
								v325 = 4u32.wrapping_mul(v309);
								v326 = add_r(v132, splat(v325 as u32));
								{ let i = words2(v326); stj_u32(v321, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(add_r(v50, splat(680u32 as u32)), splat(v325 as u32));
								{ let i = words2(v331); stj_u32(v321, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v335 = bic_r(v321, v128);
								v336 = any(&v335);
								if v336 {
									v339 = v309.wrapping_add(1u32);
									(v308, v309) = (v335, v339);
									continue 'l16;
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
					'b35: {
						v312 = v138;
						v313 = and_r(v129, v312);
						v314 = any(&v313);
						if v314 {
							v342 = add_r(v50, splat(420u32 as u32));
							stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v342, 1, v313, v142);
							v346 = add_r(v50, splat(408u32 as u32));
							stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v346, 1, v313, v152);
							break 'b35;
						} else {
							break 'b35;
						}
					}
					'b47: {
						v352 = add_r(v50, splat(16u32 as u32));
						v355 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v352), 1);
						v357 = ceq_r(v355, splat(0u32 as u32));
						v358 = and_r(v129, v357);
						v359 = bic_r(v129, v357);
						v360 = any(&v358);
						if v360 {
							'b50: {
								v363 = cne_r(v65, splat(4294967295u32 as u32));
								v364 = and_r(v358, v363);
								v365 = any(&v364);
								if v365 {
									v371 = fla((fp as u64).wrapping_add(19456), 4);
									v596 = (fp as u64).wrapping_add(19456);
									v372 = fla((fp as u64).wrapping_add(19712), 4);
									v597 = (fp as u64).wrapping_add(19712);
									v373 = i039a4427ee41ee67(cx, fp.wrapping_add(22016), v364, a0, v98, v65, v596, v597);
									v374 = cne_r(v373, splat(4294967295u32 as u32));
									v375 = v374;
									v376 = and_r(v364, v375);
									v377 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
									v379 = and_r(v374, cne_r(v377, splat(4294967295u32 as u32)));
									v380 = v379;
									v381 = and_r(v364, v380);
									v382 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r))));
									v383 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r))));
									v386 = bsl_r(v364, and_r(v379, cne_r(v382, v383)), splat(if false { u32::MAX } else { 0 }));
									v389 = v386;
									break 'b50;
								} else {
									v389 = splat(if false { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v390 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v358, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							(v393, v394) = (v358, v389);
							'l54: loop {
								'b65: {
									v395 = any(&v393);
									if v395 {
										v403 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r))));
										v404 = clt_r(v403, v122);
										v407 = and_r(v404, ceq_r(v394, R([vdupq_n_u32(0); 2])));
										v408 = and_r(v393, v407);
										v409 = any(&v408);
										if v409 {
											'b73: {
												v412 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r))));
												v413 = cne_r(v412, v65);
												v414 = v413;
												v415 = and_r(v408, v414);
												v416 = any(&v415);
												if v416 {
													v419 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r))));
													v420 = ieebfa04f09272fdf(cx, fp.wrapping_add(22016), v415, a0, v98, v419);
													v421 = bsl_r(v415, v420, v413);
													v424 = v421;
													break 'b73;
												} else {
													v424 = v413;
													break 'b73;
												}
											}
											'b85: {
												v425 = v424;
												v426 = and_r(v408, v425);
												v427 = any(&v426);
												if v427 {
													v429 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r))));
													v430 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v426) as u64 * 4)) as *const u32).read_unaligned();
													v431 = ib622d8bff2cbd573(cx, fp.wrapping_add(22016), v426, a0, v98, v430);
													v433 = bsl_r(v426, lt64(splat64(0u64 as u64), v431), v424);
													v436 = v433;
													break 'b85;
												} else {
													v436 = v424;
													break 'b85;
												}
											}
											v437 = bsl_r(v408, v436, v394);
											v438 = bic_r(v408, v128);
											v439 = any(&v438);
											if v439 {
												v441 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r))));
												{ let v = add_r(v441, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v438, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												(v393, v394) = (v438, v437);
												continue 'l54;
											} else {
												v397 = v437;
												break 'b65;
											}
										} else {
											v397 = v394;
											break 'b65;
										}
									} else {
										v397 = v394;
										break 'b65;
									}
								}
								v398 = bic_r(v358, v128);
								v399 = v397;
								v400 = and_r(v398, v399);
								v401 = bsl_r(v400, splat(1u32 as u32), splat(0u32 as u32));
								v368 = v401;
								break 'b47;
							}
						} else {
							v368 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b57: {
						v369 = any(&v359);
						if v369 {
							v447 = cne_r(v355, splat(4u32 as u32));
							v448 = and_r(v359, v447);
							v449 = any(&v448);
							if v449 {
								v454 = add_r(v50, splat(408u32 as u32));
								v457 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v448, v454), 1);
								v458 = add_r(v50, splat(0u32 as u32));
								v461 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v448, v458), 1);
								v462 = v461;
								v463 = add_r(v50, splat(420u32 as u32));
								v466 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v448, v463), 1);
								v467 = cat_w(v466, R([vdupq_n_u32(0); 2]));
								v468 = v462;
								v470 = lt64(splat64(1u64 as u64), v467);
								v471 = bic_r(v448, v470);
								v473 = ia535c5f3056ad31d(cx, fp.wrapping_add(22016), v448, v468, bsl_w(v471, splat64(1u64 as u64), v467));
								v475 = lt64(splat64(1u64 as u64), v457);
								v476 = bic_r(v448, v475);
								v477 = bsl_w(v476, splat64(1u64 as u64), v457);
								(v480, v481, v482, v483) = (v448, 0u32, v477, splat(if false { u32::MAX } else { 0 }));
								'l60: loop {
									'b72: {
										v484 = any(&v480);
										if v484 {
											v492 = clt_r(splat(v481 as u32), v122);
											v493 = and_r(v480, v492);
											v494 = any(&v493);
											if v494 {
												'b82: {
													v497 = ieebfa04f09272fdf(cx, fp.wrapping_add(22016), v493, a0, v98, splat(v481 as u32));
													v499 = ceq_r(v497, R([vdupq_n_u32(0); 2]));
													v500 = and_r(v493, v499);
													v501 = bic_r(v493, v500);
													v502 = bic_r(v501, v128);
													v503 = any(&v502);
													if v503 {
														'b86: {
															v506 = add_r(v50, splat(152u32 as u32));
															v507 = 4u32.wrapping_mul(v481);
															v508 = add_r(v506, splat(v507 as u32));
															v511 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v502, v508), 1);
															v512 = cat_w(v511, R([vdupq_n_u32(0); 2]));
															v513 = ib622d8bff2cbd573(cx, fp.wrapping_add(22016), v502, a0, v98, v481);
															v514 = lt64(splat64(0u64 as u64), v512);
															v517 = and_r(v514, lt64(v512, v513));
															v518 = and_r(v502, v517);
															v519 = any(&v518);
															if v519 {
																v527 = ia535c5f3056ad31d(cx, fp.wrapping_add(22016), v518, v482, v513);
																v529 = bsl_w(v518, bsl_w(v518, { let w0 = l64(v527); let w1 = l64(v512); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v482);
																v532 = v529;
																break 'b86;
															} else {
																v532 = v482;
																break 'b86;
															}
														}
														v533 = eq64(v457, splat64(0u64 as u64));
														v534 = v533;
														v535 = and_r(v502, v534);
														v537 = add_r(add_r(v50, splat(88u32 as u32)), splat(v481 as u32));
														v540 = ld_u8(base_on(&v535, 0u64.wrapping_add((a3 as u64))), ix_on(v535, v537), 1);
														v543 = and_r(v533, cne_r(v540, splat(0u32 as u32)));
														v544 = v543;
														v545 = and_r(v502, v544);
														v547 = lt64(splat64(1u64 as u64), v512);
														v548 = bic_r(v545, v547);
														v553 = and_r(v543, ge64(v513, mul64(splat64(2u64 as u64), bsl_w(v548, splat64(1u64 as u64), v512))));
														v554 = and_r(v502, v553);
														v555 = bsl_r(v554, splat(if true { u32::MAX } else { 0 }), v483);
														(v522, v523) = (v532, v555);
														break 'b82;
													} else {
														(v522, v523) = (v482, v483);
														break 'b82;
													}
												}
												v524 = bic_r(v493, v128);
												v525 = any(&v524);
												if v525 {
													v557 = v481.wrapping_add(1u32);
													(v480, v481, v482, v483) = (v524, v557, v522, v523);
													continue 'l60;
												} else {
													(v486, v487) = (v522, v523);
													break 'b72;
												}
											} else {
												(v486, v487) = (v482, v483);
												break 'b72;
											}
										} else {
											(v486, v487) = (v482, v483);
											break 'b72;
										}
									}
									v488 = bic_r(v448, v128);
									v489 = any(&v488);
									if v489 {
										'b91: {
											v560 = and_r(v488, v312);
											v561 = any(&v560);
											if v561 {
												'b94: {
													v564 = lt64(v473, splat64(250u64 as u64));
													v566 = and_r(v564, ge64(v457, splat64(250u64 as u64)));
													v567 = v566;
													v568 = bic_r(v560, v567);
													v569 = any(&v568);
													if v569 {
														v583 = icfe87910c8937a94(cx, fp.wrapping_add(22016), v568, 8u64, v473);
														v585 = bsl_r(v568, lt64(v583, v457), v566);
														v588 = v585;
														break 'b94;
													} else {
														v588 = v566;
														break 'b94;
													}
												}
												v589 = bsl_r(v560, v588, v138);
												v572 = v589;
												break 'b91;
											} else {
												v572 = v138;
												break 'b91;
											}
										}
										v573 = v572;
										v574 = and_r(v488, v573);
										v575 = bic_r(v488, v573);
										v576 = bsl_r(v574, splat(2u32 as u32), v368);
										v579 = orr_r(ge64(v486, splat64(250u64 as u64)), v487);
										v580 = and_r(v575, v579);
										v581 = bsl_r(v580, splat(1u32 as u32), v576);
										v452 = v581;
										break 'b57;
									} else {
										v452 = v368;
										break 'b57;
									}
								}
							} else {
								v452 = v368;
								break 'b57;
							}
						} else {
							v452 = v368;
							break 'b57;
						}
					}
					if v130 {
						{ let i = words2(v58); stj_u32(v129, v452, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						return ;
					} else {
						return ;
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

/// `enc_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i64123a8f06929e91(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v201: R<4>;
	let mut v205: u64;
	let mut v73: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v81: R<2>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v109: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v243: R<2>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v262: R<2>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v298: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v319: R<4>;
	let mut v321: u64;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v341: R<2>;
	let mut v349: R<2>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32_o(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32_o(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ib838387b46b52658(cx, fp.wrapping_add(17408), v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i4b719feaa8d001e8(cx, fp.wrapping_add(17408), v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words2(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words2(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v94, 1, v66, v31);
						v98 = add_r(v58, splat(4u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v98, 1, v66, splat(a2 as u32));
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ib838387b46b52658(cx, fp.wrapping_add(17408), v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words2(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words2(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words2(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i9f45db8df8a48cfa(cx, fp.wrapping_add(17408), v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								ie5faa597d617a641(cx, fp.wrapping_add(17408), v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i3f9da4aec561e000(cx, fp.wrapping_add(17408), v52, a0);
					v201 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					ifb929bde3b3be0aa(cx, fp.wrapping_add(17408), v52, v191);
					v205 = (fp as u64).wrapping_add(33280);
					cpy(at((fp as u64).wrapping_add(8448), iota(0), 216), [(v205 as u64); 8], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = ib838387b46b52658(cx, fp.wrapping_add(17408), v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i4b719feaa8d001e8(cx, fp.wrapping_add(17408), v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i4b719feaa8d001e8(cx, fp.wrapping_add(17408), v52, a3, 1u32, v217, 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words2(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words2(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words2(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v279, 1, v228, v31);
							v283 = add_r(v214, splat(4u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v283, 1, v228, splat(a2 as u32));
							v287 = add_r(v214, splat(8u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v228, v278);
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words2(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
												v362 = lda_u64(v28, v353);
												v363 = i4a784940ba2dc954(cx, fp.wrapping_add(17408), v353, v362, splat(v338 as u32));
												{ let i = words2(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v341, 1, v228, v209);
									ie5faa597d617a641(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									ie5faa597d617a641(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i646146e60d916299(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i648f5d4010847f79(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 2]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = ic8c47fa31c466659(cx, fp.wrapping_add(11264), v53, a2, a3, splat(v21 as u32));
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v66 = ic8c47fa31c466659(cx, fp.wrapping_add(11264), v53, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = ic8c47fa31c466659(cx, fp.wrapping_add(11264), v87, a2, a3, splat(v21 as u32));
									v97 = i696e224a03b7b36b(cx, fp.wrapping_add(11264), v87, a0, v46);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `enc_cost`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i64e7adf599bf1d7a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i64edb1e6fbd6cd68(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(14336);
		i6be6210647bbee44(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v17 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		v21 = (((v15.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (fp as u64).wrapping_add(21248);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v3, a0, v24);
		v26 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(32768), v3, v25, v21);
		v28 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v3, a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v3, a0, v34);
		v36 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (fp as u64).wrapping_add(28928);
		if3594141d02f52bd(cx, fp.wrapping_add(32768), v3, v35, v14, v40);
		v43 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i651c5d28560c20e8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v31: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v45: R<4>;
	let mut v51: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	v1 = k;
	v16 = fla((fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v23 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v25 = i68faf86f9c46b729(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v23)));
	v31 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v37 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v39 = i68faf86f9c46b729(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v37)));
	v45 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v51 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v57 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v59 = i68faf86f9c46b729(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v57)));
	v60 = fla((fp as u64).wrapping_add(25344), 176);
	stj_u64(v1, add64(v25, v31), |j| (((fp as u64).wrapping_add(25344)).wrapping_add(j as u64 * 176)) as *mut u8);
	v64 = fla((fp as u64).wrapping_add(25352), 176);
	stj_u64(v1, add64(v39, v45), |j| (((fp as u64).wrapping_add(25352)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(25360), 176);
	stj_u64(v1, v59, |j| (((fp as u64).wrapping_add(25360)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(25368), 176);
	stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(25368)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = fla((fp as u64).wrapping_add(25376), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(25376)).wrapping_add(j as u64 * 176)) as *mut u8);
	v74 = ld_u64(((fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	ied7466f60d0163a5(cx, fp.wrapping_add(36864), v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((fp as u64).wrapping_add(31232), 176);
	cpyb((fp as u64).wrapping_add(31232), (fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v1, a4, |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v84 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6543932ca1c07087(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ic0cc04770fe002b7(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65a40e9ca8538aaf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = i7ee742356a8b8fcc(cx, fp.wrapping_add(3584), v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v33), 1);
			v48 = ceq_r(v46, splat(8u32 as u32));
			v49 = and_r(v43, v48);
			v50 = bsl_r(v49, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v51 = orr_r(v42, v49);
			v52 = bic_r(v43, v51);
			v53 = any(&v52);
			if v53 {
				'b8: {
					v58 = a0.wrapping_add(520u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
						v87 = v84;
						break 'b8;
					} else {
						v87 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v88 = any(&v72);
					if v88 {
						'b14: {
							v90 = add_r(v33, splat(4u32 as u32));
							v93 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = ib9c49b678a185de4(cx, fp.wrapping_add(3584), v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
								v117 = bsl_r(v98, ceq_r(v115, splat(4294967295u32 as u32)), v96);
								v120 = v117;
								break 'b14;
							} else {
								v120 = v96;
								break 'b14;
							}
						}
						v121 = v120;
						v122 = and_r(v72, v121);
						v123 = bsl_r(v122, splat(4294967293u32 as u32), v50);
						v124 = orr_r(v51, v122);
						v125 = bic_r(v72, v124);
						v126 = any(&v125);
						if v126 {
							v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
							v134 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
							v135 = bsl_r(v125, v134, v87);
							(v102, v103, v104, v105) = (v124, v135, v123, v95);
							break 'b13;
						} else {
							(v102, v103, v104, v105) = (v124, v87, v123, v95);
							break 'b13;
						}
					} else {
						(v102, v103, v104, v105) = (v51, v87, v50, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v106 = bic_r(v52, v102);
				v107 = any(&v106);
				if v107 {
					v138 = ceq_r(v103, splat(4294967295u32 as u32));
					v139 = v138;
					v140 = bic_r(v106, v139);
					v144 = orr_r(v138, cne_r(R(core::array::from_fn(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v145 = and_r(v106, v144);
					v146 = bsl_r(v145, splat(4294967295u32 as u32), v104);
					v147 = orr_r(v102, v145);
					v148 = bic_r(v106, v147);
					v149 = any(&v148);
					if v149 {
						'b23: {
							v152 = cne_r(v105, splat(4294967295u32 as u32));
							v153 = v152;
							v154 = and_r(v148, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add_r(v33, splat(12u32 as u32));
								v161 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
								v164 = bsl_r(v154, cne_r(and_r(v161, splat(16777216u32 as u32)), splat(0u32 as u32)), v152);
								v167 = v164;
								break 'b23;
							} else {
								v167 = v152;
								break 'b23;
							}
						}
						'b28: {
							v168 = v167;
							v169 = and_r(v148, v168);
							v170 = any(&v169);
							if v170 {
								'b29: {
									v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(7u32 as u32))));
									v178 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
										v197 = bsl_r(v181, v196, splat(4294967295u32 as u32));
										v200 = v197;
										break 'b29;
									} else {
										v200 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v201 = ceq_r(v200, splat(4294967295u32 as u32));
								v202 = v201;
								v203 = bic_r(v169, v202);
								v207 = orr_r(v201, cne_r(R(core::array::from_fn(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v208 = and_r(v169, v207);
								v209 = bsl_r(v208, splat(4294967292u32 as u32), v146);
								v210 = orr_r(v147, v208);
								(v185, v186) = (v210, v209);
								break 'b28;
							} else {
								(v185, v186) = (v147, v146);
								break 'b28;
							}
						}
						v187 = bic_r(v148, v185);
						v188 = any(&v187);
						if v188 {
							v213 = bsl_r(v187, and_r(v103, splat(7)), v186);
							v56 = v213;
							break 'b5;
						} else {
							v56 = v186;
							break 'b5;
						}
					} else {
						v56 = v146;
						break 'b5;
					}
				} else {
					v56 = v104;
					break 'b5;
				}
			} else {
				v56 = v50;
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `rr_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65b30f1c6f728c38(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<4>;
	let mut v135: bool;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v148: R<2>;
	'b5: {
		v5 = k;
		v151 = fla((fp as u64).wrapping_add(0), 4);
		v152 = (fp as u64).wrapping_add(0);
		v153 = a2.wrapping_sub(v152);
		v154 = add64(v151, splat64(v153 as u64));
		v21 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v5, a0, a1);
		v24 = cne_r(and_r(v21, splat(65535u32 as u32)), splat(44u32 as u32));
		v25 = and_r(v5, v24);
		v26 = bic_r(v5, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(4608), 4);
			zrow((fp as u64).wrapping_add(4608), &v26, 24);
			v31 = lda_u64(a0, v26);
			{ let v: R<4> = v31; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v26, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v26, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4608)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v33 = fla((fp as u64).wrapping_add(4864), 4);
			v34 = add64(a0, splat64(8u64 as u64));
			v35 = lda_u64(v34, v26);
			v36 = add64(a0, splat64(40u64 as u64));
			v37 = lda_u64(v34, v26);
			v38 = i487e6d9eb86b0207(cx, fp.wrapping_add(6656), v26, v35, v36, v37, a1);
			{ let v = v38; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4864)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v26, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4864)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v40 = fla((fp as u64).wrapping_add(4992), 4);
			v41 = lda_u64(v34, v26);
			v42 = lda_u64(v34, v26);
			v43 = i7d1d6ba40840015e(cx, fp.wrapping_add(6656), v26, v41, v36, v42, a1);
			{ let v = v43; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4992)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v26, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v45 = fla((fp as u64).wrapping_add(5120), 4);
			{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v26, v, |j| (((fp as u64).wrapping_add(5120)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
			v47 = fla((fp as u64).wrapping_add(5632), 4);
			cpyw((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(4608), &v26, 24);
			v49 = fla((fp as u64).wrapping_add(1536), 4);
			cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(5632), &v26, 24);
			v52 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			v54 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v56 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v57 = clt_r(v54, v56);
			v58 = v57;
			v59 = and_r(v26, v58);
			v61 = add64(v52, cat_w(v54, R([vdupq_n_u32(0); 2])));
			v62 = lda_u8(v61, v59);
			v65 = and_r(v57, ceq_r(v62, splat((45i64 as i32) as u32)));
			v66 = lda_u8(v61, v59);
			v68 = ceq_r(v66, splat((45i64 as i32) as u32));
			v69 = v68;
			v70 = bic_r(v59, v69);
			v71 = lda_u8(v61, v70);
			v76 = and_r(v57, orr_r(v68, ceq_r(v71, splat((43i64 as i32) as u32))));
			v77 = and_r(v26, v76);
			v79 = bsl_r(v77, add_r(v54, splat(1u32 as u32)), v54);
			v81 = ceq_r(v79, v56);
			v82 = and_r(v26, v81);
			v83 = orr_r(v25, v82);
			v84 = bic_r(v26, v83);
			v85 = any(&v84);
			if v85 {
				v90 = v65;
				v91 = bic_r(v84, v90);
				v92 = bsl_w(v91, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v95, v96, v97, v98, v99) = (v84, v79, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v83);
				'l6: loop {
					'b11: {
						v100 = any(&v95);
						if v100 {
							v109 = clt_r(v96, v56);
							v110 = and_r(v95, v109);
							v111 = any(&v110);
							if v111 {
								v116 = lda_u8(add64(v52, cat_w(v96, R([vdupq_n_u32(0); 2]))), v110);
								v118 = sub_r(v116, splat(48u32 as u32));
								v119 = cgt_r(v118, splat(9u32 as u32));
								v120 = v119;
								v121 = bic_r(v110, v120);
								v122 = cat_w(v118, R([vdupq_n_u32(0); 2]));
								v123 = sub64(v92, v122);
								v127 = orr_r(v119, lt64(({ let w0 = l64(v123); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v97));
								v128 = and_r(v110, v127);
								v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v98);
								v130 = orr_r(v99, v128);
								v131 = bic_r(v110, v130);
								v134 = bsl_w(v131, add64(mul64(v97, splat64(10u64 as u64)), v122), v97);
								v135 = any(&v131);
								if v135 {
									v139 = bsl_r(v131, add_r(v96, splat(1u32 as u32)), v96);
									(v95, v96, v97, v98, v99) = (v131, v139, v134, v129, v130);
									continue 'l6;
								} else {
									(v102, v103, v104) = (v130, v134, v129);
									break 'b11;
								}
							} else {
								(v102, v103, v104) = (v99, v97, v98);
								break 'b11;
							}
						} else {
							(v102, v103, v104) = (v99, v97, v98);
							break 'b11;
						}
					}
					v105 = bic_r(v84, v102);
					v106 = any(&v105);
					if v106 {
						v142 = bic_r(v105, v90);
						v144 = sub64(splat64(0u64 as u64), v103);
						{ let v: R<4> = bsl_w(v142, v103, v144); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v153 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v148 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v104);
						v88 = v148;
						break 'b5;
					} else {
						v88 = v104;
						break 'b5;
					}
				}
			} else {
				v88 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v88 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v88;
}

/// `phase_gone`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65c4c13532b03cbe(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b3: {
		v2 = k;
		v16 = lda_u64(a1, v2);
		v17 = lda_u64(a1, v2);
		v19 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v21 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v23 = lda_u32_o(add64(v17, splat64(28u64 as u64)), v2);
		v25 = cne_r(v23, splat(0u32 as u32));
		v26 = bic_r(v2, v25);
		v27 = bsl_r(v26, v19, v21);
		v32 = lda_u32_o(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v32);
		v40 = lda_u32_o(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 2]))), v2);
		v41 = fla((fp as u64).wrapping_add(10496), 4);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			id9a61841d5c711ee(cx, fp.wrapping_add(12288), v2, a1, v40);
			v49 = fla((fp as u64).wrapping_add(15360), 4);
			cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		} else {
			i45d01906f116aa90(cx, fp.wrapping_add(12288), v2, v42, v40);
			v53 = fla((fp as u64).wrapping_add(15360), 4);
			cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		}
	}
	v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v59 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v62 = sub_r(a3, v57);
	v64 = cge_r(v62, v59);
	v65 = and_r(v2, v64);
	v66 = bic_r(v2, v65);
	v67 = any(&v66);
	if v67 {
		v69 = add64(a2, splat64(352u64 as u64));
		v70 = lda_u64(v69, v66);
		v71 = lo::<2, 4>(v70);
		v72 = add_r(v61, v62);
		v73 = ieaae42507828386b(cx, fp.wrapping_add(12288), v66, a0, a1, v57);
		v74 = add_r(v71, splat(40u32 as u32));
		v76 = i4b1fc0a21cf59ee9(cx, fp.wrapping_add(14336), v66, a2, v74, v72, 0u32, v73);
		v77 = lda_u64(v69, v66);
		v78 = lo::<2, 4>(v77);
		v79 = lda_u64(a1, v66);
		v81 = lda_u32(add64(a1, splat64(44u64 as u64)), v66);
		v85 = lda_u32_o(add64(v79, cat_w(add_r(v81, v36), R([vdupq_n_u32(0); 2]))), v66);
		v86 = add_r(v78, splat(40u32 as u32));
		v88 = i4b1fc0a21cf59ee9(cx, fp.wrapping_add(14336), v66, a2, v86, v72, 1u32, cat_w(v85, R([vdupq_n_u32(0); 2])));
		return ;
	} else {
		return ;
	}
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65c85250f07e6a42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words2(v19); let ys = words2(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `reach`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65f176a58fd6c97a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

