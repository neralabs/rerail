//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac65ed64d893059b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(512), 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, add64(a0, splat64(((((623u32 & v9)) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(520), 64);
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(524), 64);
	{ let i = words1(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(528), 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(532), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64).wrapping_add(532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(536), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla((cx.fp as u64).wrapping_add(540), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla((cx.fp as u64).wrapping_add(544), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla((cx.fp as u64).wrapping_add(548), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64).wrapping_add(548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla((cx.fp as u64).wrapping_add(552), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64).wrapping_add(552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla((cx.fp as u64).wrapping_add(556), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64).wrapping_add(556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(560), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla((cx.fp as u64).wrapping_add(564), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64).wrapping_add(564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla((cx.fp as u64).wrapping_add(568), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64).wrapping_add(568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla((cx.fp as u64).wrapping_add(572), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64).wrapping_add(572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla((cx.fp as u64).wrapping_add(3072), 64);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(512), &v1, 64);
	return ;
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac854ce76642b7b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = id2cf5bb2f06931c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaca03b4627c183b8(cx: Cx) {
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
	ie7c7f72ad9a1c134(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaca2157dbb592324(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v189: R<1>;
	let mut v194: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: u64;
	let mut v212: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v296: bool;
	let mut v259: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v323: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v273: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v332: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i919b7b49f0d2bc2e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, splat(v133 as u32));
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v217 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v218 = and_r(v192, v217);
								v219 = any(&v218);
								if v219 {
									v223 = bsl_r(v218, mul_r(v193, splat(2u32 as u32)), v193);
									v224 = bic_r(v218, v125);
									(v192, v193) = (v224, v223);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v199 = (!7u32);
						v200 = (v198 & v199);
						v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = (l64(cat_w(v209, R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
						v212 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v211);
						if ((!v212)) {
							return ;
						} else {
							if v127 {
								(v231, v232, v233, v234) = (v126, splat(0u32 as u32), splat(0u32 as u32), v207);
								'l31: loop {
									'b36: {
										v235 = any(&v231);
										if v235 {
											v238 = clt_r(v232, splat(v133 as u32));
											v239 = and_r(v231, v238);
											v240 = any(&v239);
											if v240 {
												v244 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v232));
												v246 = add64(splat64(v132 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
												v247 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v244), 1);
												v248 = add_r(v244, splat(4u32 as u32));
												v251 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v248), 1);
												{ let i = words1(v244); stj_u32(v239, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												(v255, v256, v257, v258) = (v239, splat(0u32 as u32), v233, v234);
												'l37: loop {
													'b47: {
														v259 = any(&v255);
														if v259 {
															v267 = clt_r(v256, v251);
															v268 = and_r(v255, v267);
															v269 = any(&v268);
															if v269 {
																v273 = add_r(v202, mul_r(splat(4u32 as u32), v257));
																{ let i = words1(v273); stj_u32(v268, v258, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v278 = bsl_r(v268, add_r(v257, splat(1u32 as u32)), v257);
																v281 = bsl_r(v268, add_r(v258, mul_r(splat(4u32 as u32), v247)), v258);
																v282 = bic_r(v268, v125);
																v283 = any(&v282);
																if v283 {
																	v287 = bsl_r(v282, add_r(v256, splat(1u32 as u32)), v256);
																	(v255, v256, v257, v258) = (v282, v287, v278, v281);
																	continue 'l37;
																} else {
																	(v261, v262) = (v278, v281);
																	break 'b47;
																}
															} else {
																(v261, v262) = (v257, v258);
																break 'b47;
															}
														} else {
															(v261, v262) = (v257, v258);
															break 'b47;
														}
													}
													v263 = bic_r(v239, v125);
													v264 = any(&v263);
													if v264 {
														v291 = bsl_r(v263, add_r(v232, splat(1u32 as u32)), v232);
														(v231, v232, v233, v234) = (v263, v291, v261, v262);
														continue 'l31;
													} else {
														(v294, v295) = (v126, splat(0u32 as u32));
														break 'b36;
													}
												}
											} else {
												(v294, v295) = (v126, splat(0u32 as u32));
												break 'b36;
											}
										} else {
											(v294, v295) = (v126, splat(0u32 as u32));
											break 'b36;
										}
									}
									'l36: loop {
										'b44: {
											v296 = any(&v294);
											if v296 {
												v317 = clt_r(v295, mul_r(splat(2u32 as u32), v193));
												v318 = and_r(v294, v317);
												v319 = any(&v318);
												if v319 {
													v323 = add_r(splat(v200 as u32), mul_r(splat(4u32 as u32), v295));
													{ let i = words1(v323); stj_u32(v318, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v327 = bic_r(v318, v125);
													v328 = any(&v327);
													if v328 {
														v332 = bsl_r(v327, add_r(v295, splat(1u32 as u32)), v295);
														(v294, v295) = (v327, v332);
														continue 'l36;
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											} else {
												break 'b44;
											}
										}
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v202)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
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

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaccca5e3e10bbbe7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 15] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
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
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacce7fa8eee11d38(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i830366d001da928b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i830366d001da928b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd0c9daa7c1be14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = if12fc8daf8d43e3b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd89418600048fe(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 15] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad2a7a843be0f7d4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 15] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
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
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad65ac469e9f23c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: u32;
	let mut v77: R<2>;
	let mut v79: u32;
	let mut v82: R<2>;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v92: R<1>;
	let mut v95: R<1>;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = mul_r(splat(2u32 as u32), a3);
	v50 = add_r(splat(v46 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(0u32 as u32))));
	v53 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v50), 1);
	sta_u32(a5, v8, v53);
	v55 = lda_u32(a5, v8);
	v56 = fla((cx.fp as u64).wrapping_add(7936), 168);
	i4dcd47bc60bbbdb2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v8, 168);
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 168), &v8, 168);
	v61 = add64(a4, splat64(168u64 as u64));
	v62 = lda_u32(a5, v8);
	v66 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(0u32 as u32))));
	v69 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v8, v66), 1);
	sta_u64(v61, v8, v69);
	v72 = add64(a4, splat64(176u64 as u64));
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v72, v8, splat64(((v74 as i64)) as u64));
	v77 = add64(a4, splat64(184u64 as u64));
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v77, v8, splat64(((v79 as i64)) as u64));
	v82 = add64(a4, splat64(192u64 as u64));
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v82, v8, splat64(((v84 as i64)) as u64));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v92 = add_r(splat(v89 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32))));
	v95 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v92), 1);
	return v95;
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7928a2cece8ca6(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, splat(a1 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla((cx.fp as u64).wrapping_add(7424), 80);
								v34 = fla((cx.fp as u64).wrapping_add(9984), 80);
								v35 = (l64(a0)[first(&v29) & 15] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v19);
									v43 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v29, 80);
									break 'b12;
								} else {
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, v35, v19);
									v47 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(22016), &v29, 80);
									break 'b12;
								}
							}
							'b15: {
								cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v29, 80);
								v51 = i6d7ca8238fa6bc61(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v33, a2);
								v52 = cne_r(v51, splat(4294967295u32 as u32));
								v53 = v52;
								v54 = and_r(v29, v53);
								v55 = any(&v54);
								if v55 {
									v57 = iff9601ed49fb8b93(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v54, a0, splat(a1 as u32), v51);
									v58 = bsl_r(v54, v57, v52);
									v61 = v58;
									break 'b15;
								} else {
									v61 = v52;
									break 'b15;
								}
							}
							v62 = v61;
							v63 = and_r(v29, v62);
							v64 = bsl_r(v63, v51, v20);
							v65 = orr_r(v21, v63);
							v66 = bic_r(v29, v65);
							v67 = fla((cx.fp as u64).wrapping_add(7476), 80);
							v68 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
							v69 = bsl_r(v66, v68, v19);
							(v18, v19, v20, v21) = (v66, v69, v64, v65);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = i7805bdcd6508e755(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7981e66a5e108a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i5dc3435b84ccb090(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = ibf443a5e4b5681ad(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 1]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i8e08e404806ca1ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7a998fc798ab4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b3: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v22 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v21, a4);
		v23 = (a5 == 6u32);
		if v23 {
			v29 = splat(if v23 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v26 = i5b43cad45b912764(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v22);
			v27 = cne_r(v26, splat(a5 as u32));
			v29 = v27;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = bic_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = (((v13 as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v34 as u32), a3), splat(0u32 as u32))));
			v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v31, v38), 1);
			v42 = idd0228e56226f6a4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, a1, v41);
			v44 = bsl_r(v31, ceq_r(v42, R([vdupq_n_u32(0); 1])), v29);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v29;
			break 'b6;
		}
	}
	v48 = v47;
	v49 = and_r(v1, v48);
	v50 = bic_r(v1, v49);
	return bsl_r(v50, v22, splat(4294967295u32 as u32));
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8e8431316ce06d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = i50a48bbd5bf5cd18(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i845a633be13f91c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad9027f48312d0e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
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
		v7 = 0u32;
		v17 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v25)) as u32), v20);
		v29 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<1, 2>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v7 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words1(v63)[first(&v58) & 15] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (words1(v38)[first(&v67) & 15] as u32);
					v69 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, a0, a1, a2, 4u32, v68);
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

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1580a29c1ca297(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v46: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v44: u32;
	'b3: {
		v3 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(7628);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
		v25 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v39 = (((v30 as u64)) as *const u64).read_unaligned();
			v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v41.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae27b1d38b4cdad5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5b74886a96b065(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			iec84eb1a2aedaa28(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae6065fa8434ebce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v33: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v100: u32;
	v3 = k;
	v9 = 0u64;
	v14 = and_r(a1, splat(15));
	v15 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
	v16 = a2.checked_div(16u32).unwrap_or(0);
	(v18, v19) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v20 = id2959aa9ba3f16ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v18, v19);
			v22 = cge_r(v14, splat(v19 as u32));
			v23 = and_r(v3, v22);
			v25 = bsl_w(v23, add64(v18, v20), v18);
			v26 = any(&v3);
			if v26 {
				v33 = v19.wrapping_shl(1u32 as u32);
				if v26 {
					if ((v33 < 16u32)) {
						(v18, v19) = (v25, v33);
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
		'b11: {
			v29 = ceq_r(v14, splat(15u32 as u32));
			v30 = and_r(v3, v29);
			v31 = any(&v30);
			if v31 {
				v41 = mul_r(splat(2u32 as u32), v15);
				v44 = add64(splat64(a3 as u64), mul64(cat_w(v41, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v41); stj_u32(v30, (lo::<1, 2>(v25)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = add_r(v41, splat(1u32 as u32));
				v50 = add64(splat64(a3 as u64), mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v47); stj_u32(v30, (lo::<1, 2>(shr64(v25, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v16)) {
				(v59, v60, v61, v62) = (0u32, splat64(v9 as u64), splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v59);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v59 as u32), v15);
					v79 = and_r(v3, v78);
					v80 = bic_r(v3, v78);
					v82 = bsl_w(v80, splat64(0u64 as u64), bsl_w(v79, splat64(v76 as u64), v60));
					v83 = add64(v61, v82);
					v84 = v62.wrapping_add(v76);
					if v26 {
						v100 = v59.wrapping_add(1u32);
						if v26 {
							if ((v100 < v16)) {
								(v59, v60, v61, v62) = (v100, v82, v83, v84);
								continue 'l14;
							} else {
								(v86, v87) = (v83, v84);
								break 'b15;
							}
						} else {
							(v86, v87) = (v83, v84);
							break 'b15;
						}
					} else {
						(v86, v87) = (v83, v84);
						break 'b15;
					}
				}
			} else {
				(v86, v87) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v89 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words1(iota(0)); stj_u64(v3, sub64(add64(v86, v25), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v93 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v87 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v95 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae679312cf617f60(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae764df43cfab6be(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = id0b44a0dc965c77f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i24f58c8f044f0781(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae7b2d49bd0f0006(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v227: bool;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v214: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v195: R<1>;
	let mut v197: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	v15 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v15, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v15, v109);
		v111 = bic_r(v15, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v145 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b28: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b28;
								} else {
									v194 = 0u32;
									break 'b28;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b29: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b29;
								} else {
									v214 = bsl_r(v111, { let w0 = words1(v92); let w1 = words1(splat(v177 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v216 = v214;
									break 'b29;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			(v225, v226) = (v111, splat(0u32 as u32));
			'l16: loop {
				'b27: {
					v227 = any(&v225);
					if v227 {
						v244 = clt_r(v226, splat(v135 as u32));
						v245 = and_r(v225, v244);
						v246 = any(&v245);
						if v246 {
							v250 = add_r(v140, mul_r(splat(4u32 as u32), v226));
							{ let i = words1(v250); stj_u32(v245, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v254 = bic_r(v245, v110);
							v255 = any(&v254);
							if v255 {
								v259 = bsl_r(v254, add_r(v226, splat(1u32 as u32)), v226);
								(v225, v226) = (v254, v259);
								continue 'l16;
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					} else {
						break 'b27;
					}
				}
				v229 = add_r(v140, splat(0u32 as u32));
				{ let i = words1(v229); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v233 = add_r(v140, splat(4u32 as u32));
				{ let i = words1(v233); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v237 = add_r(v140, splat(8u32 as u32));
				{ let i = words1(v237); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v135 > 4u32)) {
					v262 = add_r(v140, splat(16u32 as u32));
					{ let i = words1(v262); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea99a29f57cd85b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v129: u64;
	let mut v130: i32;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = i7d9c2ec58ce56695(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, a1, a2);
				v30 = fla((cx.fp as u64).wrapping_add(15616), 80);
				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, v29);
				v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v60, a3, v65, 0u32);
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, a1, a2);
											idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, v115);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v55, a6, a7, v113, v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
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
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v129 = a6.wrapping_add(((v124.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64)));
							v130 = (v122 as i32);
							(((v129 as u64)) as *mut i32).write_unaligned(v130);
							i1a04234afa650bcb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeb8e961220f7635(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(336u64 as u64)), v0);
			v21 = lda_u32(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = ic0ae4f6c4a6a3615(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i5e23bdd161cd8a02(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaed354d663237d74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u64;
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
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u64;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: R<1>;
	v10 = k;
	v49 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(16u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v61, v146);
				v148 = iad7a998fc798ab4d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v122, v147, v125, v89, v135, 5u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = (cx.fp as u64).wrapping_add(22784);
						i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
						v170 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 48);
						core::ptr::copy((v168 as u64) as *const u8, (v157 as u64) as *mut u8, 48);
						v173 = id1fcd42635dfde85(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v122, v125, v89, v135);
						v174 = v173;
						v175 = and_r(v153, v174);
						v176 = bic_r(v153, v174);
						v177 = any(&v175);
						if v177 {
							v181 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v61, v181);
							v185 = v182;
							break 'b17;
						} else {
							v185 = v49;
							break 'b17;
						}
					}
					'b20: {
						v186 = any(&v176);
						if v186 {
							v189 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v61, v189);
							v191 = bsl_w(v176, splat64(v190 as u64), splat64(v185 as u64));
							v194 = v191;
							break 'b20;
						} else {
							v194 = splat64(v185 as u64);
							break 'b20;
						}
					}
					v196 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v196);
					v199 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v200 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v199);
					v201 = (((v145 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v201);
					v203 = (((v158 as u64)) as *const u32).read_unaligned();
					v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v203);
					v206 = iabfe02bb67d61486(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v197 as u64), splat64(v200 as u64), splat64(v202 as u64), splat64(v204 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 5u32, v194, and_r(v134, splat(268435455u32 as u32)));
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
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf02a7dbb201c995(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words1(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf36f3bed7d94f26(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v15 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v37 = 1u32;
			break 'b3;
		}
	}
	return v37;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf50a313f1e82a51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

