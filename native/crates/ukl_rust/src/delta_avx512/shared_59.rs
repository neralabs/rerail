//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9d19017e77808f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9fbf1e66135b16e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, splat(v10 as u32), splat(a2 as u32));
			i6743dcd88074d0ec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
						continue 'l3;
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

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea07c1df0b1bc0fb(cx: Cx) {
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
	i9767131f0c58d82c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea417a6c4283887d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = if2b366d342bdbda5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i8783b1e0bdf7efa6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return v5.wrapping_add(v6);
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaadab2172acbcd3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i856fde70029714b5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iead37aa538402a8f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(0u64 as u64)), v3);
			v16 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)));
				v30 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = ie30541e962af6413(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `ix_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iead642989d35d975(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v44: bool;
	let mut v46: u64;
	let mut v51: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v8 = (cx.fp as u64).wrapping_add(6912);
		v9 = (cx.fp as u64).wrapping_add(22016);
		i335d8fc656d0e2d7(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
		v11 = (cx.fp as u64).wrapping_add(67584);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 216);
		v14 = (cx.fp as u64).wrapping_add(7128);
		v16 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		(((v14 as u64)) as *mut u32).write_unaligned(((v16 as u32)));
		v19 = v8.wrapping_add(232u64);
		v20 = (cx.fp as u64).wrapping_add(28928);
		i6645eece194e1d00(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
		v22 = (cx.fp as u64).wrapping_add(69120);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 240);
		core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 240);
		v25 = (cx.fp as u64).wrapping_add(7132);
		v26 = ib09c392eb358cae3(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v19);
		(((v25 as u64)) as *mut u32).write_unaligned(v26);
		v28 = (cx.fp as u64).wrapping_add(7136);
		v29 = (((v14 as u64)) as *const u32).read_unaligned();
		v33 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v28 as u64)) as *mut u32).write_unaligned(v33);
		v35 = (cx.fp as u64).wrapping_add(7140);
		(((v35 as u64)) as *mut u32).write_unaligned(1u32);
		v37 = (((v35 as u64)) as *const u32).read_unaligned();
		v38 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((v37 < v38)) {
			'l3: loop {
				v41 = (((v35 as u64)) as *const u32).read_unaligned();
				(((v35 as u64)) as *mut u32).write_unaligned(v41.wrapping_mul(2u32));
				v44 = any(&v1);
				if v44 {
					v51 = (((v35 as u64)) as *const u32).read_unaligned();
					v52 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v51 < v52)) {
						continue 'l3;
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v46 = (cx.fp as u64).wrapping_add(36864);
	core::ptr::copy((v8 as u64) as *const u8, (v46 as u64) as *mut u8, 472);
	return ;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieadd29497a3f0626(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: bool;
	let mut v17: bool;
	'b3: {
		v0 = k;
		v7 = i11fa5873742a1f92(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v10 = (!((((v7 & 2147483648u32)) != 0u32)));
		if v10 {
			v12 = i11fa5873742a1f92(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v14 = (((v12 & 65535u32)) < 51u32);
			v17 = v14;
			break 'b3;
		} else {
			v17 = v10;
			break 'b3;
		}
	}
	return v17;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb64a36e99a29449(cx: Cx) {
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
	iae7b2d49bd0f0006(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8c862d14d03c28(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v29: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, splat64(0u64 as u64));
			'l3: loop {
				v21 = lda_u32(add64(a2, splat64((((v16 as u64)).wrapping_mul(4u64)) as u64)), v4);
				v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
				v24 = (16u32.wrapping_mul(v16) as u64);
				v26 = orr_r(v17, shl64(v22, (v24 as u32) % 64));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, mul64(v29, splat64(14029467366897019727u64 as u64)));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb97ce723eab7d60(cx: Cx) {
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
	i32cad0c6aaadd021(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebafd22e7367ea91(cx: Cx) {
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
	i804d3263b5fc8bc9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_stats_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec3b1ac6fa3d306a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(71680);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, v57);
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
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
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
			v120 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v121 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(74240), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(74240), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v126 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v132 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(57856), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(57856), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(54784), 64);
			cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(54784)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(41984), 104);
			idf24261849d5900e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v142, v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(80384), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(80384), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			v153 = fla((cx.fp as u64).wrapping_add(45312), 280);
			i0a28f3b283757725(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v120, v138);
			v155 = fla((cx.fp as u64).wrapping_add(78848), 280);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(78848), &v6, 280);
			i1f4e25d2096223b5(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v138, v139, v153, v77, a30, a31, a28);
			return ;
		}
	}
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec673d65c12560e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v150: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u64;
	v36 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64).wrapping_add(7936);
	v86 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	core::ptr::copy((v86 as u64) as *const u8, (v85 as u64) as *mut u8, 176);
	v91 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(16u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v36, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v36, v130);
		v132 = bic_r(v36, v131);
		v133 = any(&v132);
		if v133 {
			v145 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v145);
			i4409db83efe9329f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v146, v102.wrapping_add(16u64), 16u32);
			v150 = (((v102.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v150.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v156 = v99.wrapping_add(8u64);
				v157 = (((v156 as u64)) as *const u32).read_unaligned();
				v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v157);
				(((v158.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v161 = (((v156 as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v161);
				(((v162.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v165 = (((v156 as u64)) as *const u32).read_unaligned();
				v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v165);
				(((v166.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v169 = (((v156 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v169);
				(((v170.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v173 = (((v156 as u64)) as *const u32).read_unaligned();
				v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v173);
				(((v174.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v177 = (((v156 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v177);
				(((v178.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v181 = (((v156 as u64)) as *const u32).read_unaligned();
				v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v181);
				(((v182.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v185 = (((v156 as u64)) as *const u32).read_unaligned();
				v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v185);
				(((v186.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v189 = (((v156 as u64)) as *const u32).read_unaligned();
				v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v189);
				(((v190.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v193 = (((v156 as u64)) as *const u32).read_unaligned();
				v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v193);
				(((v194.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v197 = (((v156 as u64)) as *const u32).read_unaligned();
				v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v197);
				(((v198.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v201 = (((v156 as u64)) as *const u32).read_unaligned();
				v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v201);
				(((v202.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = (((v156 as u64)) as *const u32).read_unaligned();
				v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v205);
				(((v206.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v209 = (((v156 as u64)) as *const u32).read_unaligned();
				v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v209);
				(((v210.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v213 = (((v156 as u64)) as *const u32).read_unaligned();
				v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v213);
				(((v214.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v217 = (((v156 as u64)) as *const u32).read_unaligned();
				v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v217);
				(((v218.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v221 = (((v156 as u64)) as *const u32).read_unaligned();
				v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v221);
				(((v222.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v225 = (((v156 as u64)) as *const u32).read_unaligned();
				v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v225);
				(((v226.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v229 = (((v156 as u64)) as *const u32).read_unaligned();
				v230 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v229);
				(((v230.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v233 = (((v156 as u64)) as *const u32).read_unaligned();
				v234 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v233);
				(((v234.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v237 = (((v156 as u64)) as *const u32).read_unaligned();
				v238 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v237);
				(((v238.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v241 = (((v156 as u64)) as *const u32).read_unaligned();
				v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v241);
				(((v242.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v245 = (((v156 as u64)) as *const u32).read_unaligned();
				v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v245);
				(((v246.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v249 = (((v156 as u64)) as *const u32).read_unaligned();
				v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v249);
				(((v250.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v253 = (((v156 as u64)) as *const u32).read_unaligned();
				v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v253);
				(((v254.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v257 = (((v156 as u64)) as *const u32).read_unaligned();
				v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v257);
				(((v258.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v261 = (((v156 as u64)) as *const u32).read_unaligned();
				v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v261);
				(((v262.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v265 = (((v156 as u64)) as *const u32).read_unaligned();
				v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v265);
				(((v266.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v269 = (((v156 as u64)) as *const u32).read_unaligned();
				v270 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v269);
				(((v270.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v273 = (((v156 as u64)) as *const u32).read_unaligned();
				v274 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v273);
				(((v274.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v277 = (((v156 as u64)) as *const u32).read_unaligned();
				v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v277);
				(((v278.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v281 = (((v156 as u64)) as *const u32).read_unaligned();
				v282 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v281);
				(((v282.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v285 = (((v156 as u64)) as *const u32).read_unaligned();
				v286 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v85, v285);
				v287 = (((v85 as u64)) as *const u64).read_unaligned();
				v288 = (((v156 as u64)) as *const u32).read_unaligned();
				v289 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v287, v288);
				v291 = (((v289.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v286, v291);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec84eb1a2aedaa28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v31: i32;
	let mut v32: i64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v74: bool;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: i32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v176: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v168: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v223: u32;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v247: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v233: R<1>;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v279: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v439: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v441: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: u32;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: u32;
	let mut v464: bool;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v443: u32;
	let mut v444: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v486: u32;
	let mut v488: u32;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v348: R<2>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: u64;
	let mut v558: R<1>;
	let mut v380: u64;
	let mut v381: u32;
	let mut v366: R<2>;
	let mut v349: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v351: u32;
	let mut v352: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: u64;
	let mut v372: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v415: R<2>;
	let mut v573: u32;
	let mut v575: u32;
	let mut v576: R<2>;
	let mut v580: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v594: R<2>;
	let mut v598: R<2>;
	let mut v596: R<2>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v588: R<1>;
	let mut v589: R<2>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v387: u32;
	let mut v426: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: u64;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v390: u32;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v31 = 0i32;
		v32 = 0i64;
		v35 = 0u64;
		v36 = (cx.fp as u64).wrapping_add(7936);
		v37 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v39 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v39 as u32)));
		v42 = (cx.fp as u64).wrapping_add(19204);
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v44 as u32)));
		v47 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v49 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 8);
		core::ptr::copy((v49 as u64) as *const u8, (v36 as u64) as *mut u8, 8);
		v52 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v55 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v55 as u32)));
		v59 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v59 as u32)));
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v63 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 8);
		core::ptr::copy((v63 as u64) as *const u8, (v52 as u64) as *mut u8, 8);
		v66 = (cx.fp as u64).wrapping_add(7940);
		v67 = (((v66 as u64)) as *const u32).read_unaligned();
		v68 = (v67 != 4294967295u32);
		if v68 {
			v70 = (!a2);
			if v70 {
				v73 = v70;
				break 'b5;
			} else {
				v77 = (cx.fp as u64).wrapping_add(8452);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 4294967295u32);
				v73 = v79;
				break 'b5;
			}
		} else {
			v73 = v68;
			break 'b5;
		}
	}
	'b8: {
		v74 = (a5 != 0u64);
		if v74 {
			v81 = (cx.fp as u64).wrapping_add(8452);
			v82 = (((v81 as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 4294967295u32);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v74;
			break 'b8;
		}
	}
	'b11: {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v88 = fla((cx.fp as u64).wrapping_add(10240), 24);
		iff1344f2f83a34aa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v36);
		v90 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v94 = fla((cx.fp as u64).wrapping_add(11776), 24);
		iff1344f2f83a34aa(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v52);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v98 = splat(if v73 { u32::MAX } else { 0 });
		v99 = and_r(v3, v98);
		v100 = bic_r(v3, v98);
		v101 = fla((cx.fp as u64).wrapping_add(9488), 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
		v103 = bsl_r(v100, splat(0u32 as u32), v102);
		if a2 {
			v105 = splat(if v86 { u32::MAX } else { 0 });
			v106 = bic_r(v3, v105);
			v107 = and_r(v106, v98);
			v108 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v109 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v112 = orr_r(splat(if v86 { u32::MAX } else { 0 }), and_r(splat(if v73 { u32::MAX } else { 0 }), ceq_r(v109, R([vdupq_n_u32(0); 1]))));
			v115 = v112;
			break 'b11;
		} else {
			v115 = splat(if a2 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	v116 = v115;
	v117 = and_r(v3, v116);
	v118 = bic_r(v3, v116);
	v119 = fla((cx.fp as u64).wrapping_add(11024), 24);
	v120 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
	v121 = bsl_r(v118, splat(0u32 as u32), v120);
	v122 = (v73 & a2);
	v123 = splat(if v122 { u32::MAX } else { 0 });
	v124 = and_r(v3, v123);
	v125 = fla((cx.fp as u64).wrapping_add(9492), 24);
	v126 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
	v128 = and_r(splat(if v122 { u32::MAX } else { 0 }), ceq_r(v126, R([vdupq_n_u32(0); 1])));
	v130 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v131 = (v130 as u32);
	(v133, v134, v135, v136) = (v3, a6, splat(v19 as u32), splat(0u32 as u32));
	'l12: loop {
		'b17: {
			v137 = any(&v133);
			if v137 {
				v140 = clt_r(v134, v103);
				v141 = and_r(v133, v140);
				v142 = any(&v141);
				if v142 {
					'b22: {
						v145 = i142d01ba4e06901a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, splat64(a0 as u64), v87, v134);
						v146 = cne_r(v145, splat(4294967295u32 as u32));
						v147 = v146;
						v148 = and_r(v141, v147);
						v149 = any(&v148);
						if v149 {
							v152 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v153 = i76c606585fc2884e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v148, a0, a1, a2, v145, v152);
							v155 = bsl_r(v148, cne_r(v153, splat((0i64 as i32) as u32)), v146);
							v158 = v155;
							break 'b22;
						} else {
							v158 = v146;
							break 'b22;
						}
					}
					v159 = v158;
					v160 = and_r(v141, v159);
					v161 = bic_r(v141, v159);
					v163 = bsl_r(v161, splat(0u32 as u32), bsl_r(v160, splat(1u32 as u32), v135));
					v165 = bsl_r(v141, add_r(v136, v163), v136);
					if v142 {
						v168 = bsl_r(v141, add_r(v134, splat(a7 as u32)), v134);
						(v133, v134, v135, v136) = (v141, v168, v163, v165);
						continue 'l12;
					} else {
						(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v165);
						break 'b17;
					}
				} else {
					(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v136);
					break 'b17;
				}
			} else {
				(v171, v172, v173, v174, v175) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v136);
				break 'b17;
			}
		}
		'l17: loop {
			'b25: {
				v176 = any(&v171);
				if v176 {
					v188 = clt_r(v172, v121);
					v189 = and_r(v171, v188);
					v190 = any(&v189);
					if v190 {
						'b34: {
							v194 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v195 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v196 = i39641738415b680f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v189, splat64(a0 as u64), v93, splat64(v52 as u64), v194, v172, v195);
							v200 = ceq_r(v196, splat((0i64 as i32) as u32));
							v201 = and_r(v189, v200);
							v202 = bic_r(v189, v201);
							v203 = any(&v202);
							if v203 {
								v206 = splat(if v86 { u32::MAX } else { 0 });
								v207 = and_r(v202, v206);
								v208 = bic_r(v202, v206);
								v210 = bsl_r(v208, splat(0u32 as u32), bsl_r(v207, splat(1u32 as u32), v173));
								v212 = bsl_r(v202, add_r(v174, v210), v174);
								v213 = v128;
								v214 = and_r(v202, v213);
								v215 = any(&v214);
								if v215 {
									v223 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v225 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v226 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v227 = i750eb1ff9b58e3b6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v214, a0, v36, v223, v225, v226, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v131);
									v229 = bsl_r(v214, add_r(v175, v227), v175);
									(v218, v219, v220) = (v210, v212, v229);
									break 'b34;
								} else {
									(v218, v219, v220) = (v210, v212, v175);
									break 'b34;
								}
							} else {
								(v218, v219, v220) = (v173, v174, v175);
								break 'b34;
							}
						}
						if v190 {
							v233 = bsl_r(v189, add_r(v172, splat(a7 as u32)), v172);
							(v171, v172, v173, v174, v175) = (v189, v233, v218, v219, v220);
							continue 'l17;
						} else {
							(v178, v179) = (v220, v219);
							break 'b25;
						}
					} else {
						(v178, v179) = (v175, v174);
						break 'b25;
					}
				} else {
					(v178, v179) = (v175, v174);
					break 'b25;
				}
			}
			'b37: {
				v180 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v178, a6, a7, a8);
				v181 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v179, a6, a7, a8);
				v183 = ceq_r(a6, splat(0u32 as u32));
				v184 = and_r(v3, v183);
				v185 = any(&v184);
				if v185 {
					'b40: {
						v236 = a9.wrapping_add(0u64);
						v237 = and_r(v184, v98);
						v238 = bic_r(v184, v98);
						v239 = any(&v237);
						if v239 {
							v250 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v237, a3, v180);
							v253 = v250;
							break 'b40;
						} else {
							v253 = splat(v19 as u32);
							break 'b40;
						}
					}
					'b46: {
						(((v236 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v238, splat(4294967295u32 as u32), v253))[last(&v184)] as u32));
						v256 = a9.wrapping_add(4u64);
						v257 = splat(if v86 { u32::MAX } else { 0 });
						v258 = and_r(v184, v257);
						v259 = bic_r(v184, v257);
						v260 = any(&v258);
						if v260 {
							v262 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v258, a5, v181);
							v265 = v262;
							break 'b46;
						} else {
							v265 = splat(v19 as u32);
							break 'b46;
						}
					}
					(((v256 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v259, splat(4294967295u32 as u32), v265))[last(&v184)] as u32));
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v244 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v245 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v247 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v247 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v3, splat(0u32 as u32), splat(v19 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v32 as u64), splat(0u32 as u32), splat64(v32 as u64));
			'l41: loop {
				'b49: {
					v279 = any(&v269);
					if v279 {
						v282 = clt_r(v270, v103);
						v283 = and_r(v269, v282);
						v284 = any(&v283);
						if v284 {
							'b54: {
								v287 = add_r(v270, a6);
								v288 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v283, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v291 = clt_r(v287, v103);
								v292 = and_r(v283, v291);
								v293 = bic_r(v283, v291);
								v294 = any(&v292);
								if v294 {
									v297 = i142d01ba4e06901a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v292, splat64(a0 as u64), v87, v287);
									v298 = bsl_r(v292, v297, v271);
									v301 = v298;
									break 'b54;
								} else {
									v301 = v271;
									break 'b54;
								}
							}
							'b62: {
								v302 = bsl_r(v293, splat(4294967295u32 as u32), v301);
								v304 = cne_r(v302, splat(4294967295u32 as u32));
								v305 = and_r(v283, v304);
								v306 = bic_r(v283, v304);
								v307 = any(&v305);
								if v307 {
									v309 = i76c606585fc2884e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v305, a0, a1, a2, v302, v288);
									v310 = bsl_r(v305, v309, v272);
									v313 = v310;
									break 'b62;
								} else {
									v313 = v272;
									break 'b62;
								}
							}
							'b70: {
								v314 = bsl_r(v306, splat((0i64 as i32) as u32), v313);
								v315 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v316 = cne_r(v314, splat((0i64 as i32) as u32));
								v317 = v316;
								v318 = and_r(v283, v317);
								v319 = bic_r(v283, v317);
								v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v273));
								v322 = fla((cx.fp as u64).wrapping_add(16896), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v283, v321, a6, a7, a8);
								v324 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v283, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v283, 8);
								v327 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v331 = and_r(v316, ceq_r(v314, splat(v131 as u32)));
								v332 = and_r(v283, v331);
								v333 = bic_r(v283, v331);
								v335 = bsl_r(v333, splat(0u32 as u32), bsl_r(v332, splat(1u32 as u32), v274));
								v336 = fla((cx.fp as u64).wrapping_add(17408), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v283, v335, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v283, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v283, 8);
								v342 = and_r(v316, splat(if ((v244 != 4294967295u32)) { u32::MAX } else { 0 }));
								v343 = and_r(v283, v342);
								v344 = any(&v343);
								if v344 {
									'b74: {
										if v344 {
											v380 = a1.wrapping_add(32u64);
											v381 = (((v380 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v381)) {
												(v351, v352) = (0u32, v276);
												'l79: loop {
													v353 = add_r(splat(v244 as u32), v275);
													v354 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v355 = add_r(v353, v354);
													v356 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
													v357 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, a0, v356, v302);
													v358 = fla((cx.fp as u64).wrapping_add(25344), 80);
													idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, a0, v357);
													v360 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v343, 80);
													v362 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v343, v358, v302, splat(v351 as u32));
													v363 = bsl_w(v343, v362, v352);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v343, a3, v355, v351, v363);
													if v344 {
														v387 = v351.wrapping_add(1u32);
														if v344 {
															v390 = (((v380 as u64)) as *const u32).read_unaligned();
															if ((v387 < v390)) {
																(v351, v352) = (v387, v363);
																continue 'l79;
															} else {
																v366 = v363;
																break 'b74;
															}
														} else {
															v366 = v363;
															break 'b74;
														}
													} else {
														v366 = v363;
														break 'b74;
													}
												}
											} else {
												v366 = v276;
												break 'b74;
											}
										} else {
											v366 = v276;
											break 'b74;
										}
									}
									v367 = add_r(splat(v244 as u32), v275);
									v368 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v369 = add_r(v367, v368);
									v371 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v372 = mul_r(splat(4u32 as u32), v369);
									{ let i = words1(v372); stj_u32(v343, v314, |j| ((0u64.wrapping_add((v371 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v343, a3, v369, v314);
									v348 = v366;
									break 'b70;
								} else {
									v348 = v276;
									break 'b70;
								}
							}
							'b80: {
								v349 = any(&v332);
								if v349 {
									v396 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v397 = add_r(v277, v396);
									v398 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v400 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v401 = ia3fbd6ecaffa9b28(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, a0, v398, v302);
									v402 = fla((cx.fp as u64).wrapping_add(25344), 80);
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, a0, v401);
									v404 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v332, 80);
									v406 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v332, v402, v302, splat(v400 as u32));
									v407 = bsl_w(v332, v406, v278);
									v409 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v397));
									{ let i = words1(v409); stj_u64(v332, v407, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v415 = v407;
									break 'b80;
								} else {
									v415 = v278;
									break 'b80;
								}
							}
							v416 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v417 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v419 = bsl_r(v283, add_r(v275, v417), v275);
							v420 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v421 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v423 = bsl_r(v283, add_r(v277, v421), v277);
							if v284 {
								v426 = bsl_r(v283, add_r(v270, splat(a7 as u32)), v270);
								(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v283, v426, v302, v314, v321, v335, v419, v348, v423, v415);
								continue 'l41;
							} else {
								(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v419, v423);
								break 'b49;
							}
						} else {
							(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v275, v277);
							break 'b49;
						}
					} else {
						(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v3, splat(0u32 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v275, v277);
						break 'b49;
					}
				}
				'l49: loop {
					'b57: {
						v439 = any(&v429);
						if v439 {
							v447 = clt_r(v430, v121);
							v448 = and_r(v429, v447);
							v449 = any(&v448);
							if v449 {
								'b63: {
									v452 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v448, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v454 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v456 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v458 = i39641738415b680f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, splat64(a0 as u64), v93, splat64(v52 as u64), v456, add_r(v430, a6), v452);
									{ let i = words1(iota(0)); stj_u32(v448, v458, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v461 = ceq_r(v460, splat((1i64 as i32) as u32));
									v463 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v464 = (v463 != 0u32);
									v465 = and_r(v461, splat(1));
									v468 = cne_r(v465, splat(((v464 as i32)) as u32));
									v469 = and_r(v448, v468);
									v470 = bic_r(v448, v468);
									v472 = bsl_r(v470, splat((-1i64 as i32) as u32), bsl_r(v469, splat((1i64 as i32) as u32), v431));
									v473 = v472;
									v474 = v128;
									v475 = and_r(v448, v474);
									v476 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v479 = and_r(v128, cne_r(v476, splat((0i64 as i32) as u32)));
									v480 = and_r(v448, v479);
									v481 = bic_r(v448, v479);
									v482 = any(&v480);
									if v482 {
										v486 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v488 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v489 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v491 = i29048dc34b6e4548(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v480, a0, v36, v486, v488, v489, v473, 0u64, 0u32, 0u64, 0u32, v131);
										v492 = bsl_r(v480, v491, v432);
										v495 = v492;
										break 'b63;
									} else {
										v495 = v432;
										break 'b63;
									}
								}
								'b71: {
									v496 = bsl_r(v481, splat(0u32 as u32), v495);
									v497 = v496;
									v498 = fla((cx.fp as u64).wrapping_add(16640), 8);
									v499 = splat(if v86 { u32::MAX } else { 0 });
									v500 = and_r(v448, v499);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v504 = and_r(splat(if v86 { u32::MAX } else { 0 }), cne_r(v501, splat((0i64 as i32) as u32)));
									v505 = and_r(v448, v504);
									v506 = bic_r(v448, v504);
									v508 = bsl_r(v506, splat(0u32 as u32), bsl_r(v505, splat(1u32 as u32), v433));
									v509 = fla((cx.fp as u64).wrapping_add(16896), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v508, a6, a7, a8);
									v511 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v448, 8);
									v514 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v515 = v497;
									v516 = fla((cx.fp as u64).wrapping_add(17408), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v515, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v448, 8);
									v520 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v521 = v473;
									v524 = ceq_r(v521, splat(v131 as u32));
									v525 = and_r(v448, v524);
									v526 = bic_r(v448, v524);
									v528 = bsl_r(v526, splat(0u32 as u32), bsl_r(v525, v515, v434));
									v529 = fla((cx.fp as u64).wrapping_add(17920), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v448, v528, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v448, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v448, 8);
									v533 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v535 = and_r(splat(if v86 { u32::MAX } else { 0 }), cne_r(v533, splat((0i64 as i32) as u32)));
									v536 = v535;
									v537 = and_r(v448, v536);
									v538 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
									v541 = and_r(v535, cne_r(v538, splat(4294967295u32 as u32)));
									v542 = and_r(v448, v541);
									v543 = any(&v542);
									if v543 {
										v545 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v546 = add_r(v545, v435);
										v547 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v548 = add_r(v546, v547);
										v549 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v542, a5, v548, 0u32, v549);
										v551 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v552 = add_r(v551, v435);
										v553 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v554 = add_r(v552, v553);
										v555 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v557 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v558 = mul_r(splat(4u32 as u32), v554);
										{ let i = words1(v558); stj_u32(v542, v555, |j| ((0u64.wrapping_add((v557 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i16fabf052fae028b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v542, a5, v554, v555);
										break 'b71;
									} else {
										break 'b71;
									}
								}
								'b83: {
									v568 = cne_r(v515, splat(0u32 as u32));
									v569 = and_r(v448, v568);
									v570 = any(&v569);
									if v570 {
										'b88: {
											v573 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v575 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v576 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v244 != 4294967295u32)) {
												v594 = bsl_w(v569, splat64(a3 as u64), v436);
												v598 = v594;
												break 'b88;
											} else {
												v596 = bsl_w(v569, splat64(0u64 as u64), v436);
												v598 = v596;
												break 'b88;
											}
										}
										v599 = add_r(splat(v244 as u32), v437);
										v600 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v601 = add_r(v599, v600);
										v602 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v603 = add_r(v438, v602);
										v604 = (l64(v598)[first(&v569) & 15] as u64);
										v605 = if0e39b049780bb2f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v569, a0, v36, v573, v575, v576, v521, v604, v601, a4, v603, v131);
										v580 = v598;
										break 'b83;
									} else {
										v580 = v436;
										break 'b83;
									}
								}
								v581 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v582 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v584 = bsl_r(v448, add_r(v435, v582), v435);
								v585 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v586 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v588 = bsl_r(v448, add_r(v437, v586), v437);
								v589 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v590 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v592 = bsl_r(v448, add_r(v438, v590), v438);
								if v449 {
									v608 = bsl_r(v448, add_r(v430, splat(a7 as u32)), v430);
									(v429, v430, v431, v432, v433, v434, v435, v436, v437, v438) = (v448, v608, v472, v496, v508, v528, v584, v580, v588, v592);
									continue 'l49;
								} else {
									v441 = v592;
									break 'b57;
								}
							} else {
								v441 = v438;
								break 'b57;
							}
						} else {
							v441 = v438;
							break 'b57;
						}
					}
					v443 = (words1(v441)[first(&v3) & 15] as u32);
					v444 = id1fbcd43484ba5e2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v443, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec92a9530b97b5ce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i993a172738875c79(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecf949d6e92f06d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7d4039b990d99136(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icba5d604087ff610(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1279fe6077e85a(cx: Cx) {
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
	icbf2e2121cbf2d8f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedce89a435a9cbe0(cx: Cx) {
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
	i29d3bd5fbb65f9ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee0eee397814bbec(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: i64;
	let mut v14: R<1>;
	let mut v20: R<2>;
	v3 = k;
	v8 = lda_u64(a0, v3);
	v9 = lda_u64(a0, v3);
	v12 = (((112u32 & ((!7u32)))) as i64);
	v14 = lda_u32(add64(v9, splat64(112u64 as u64)), v3);
	v20 = add64(v8, cat_w((lo::<1, 2>(add64(splat64(v12 as u64), mul64(sx64(v14), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
	return add64(v20, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
}

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee1281b472827f01(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v100: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v36 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = iae764df43cfab6be(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v58 = iae764df43cfab6be(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 1])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 1]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = iae764df43cfab6be(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a1); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = iae764df43cfab6be(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words1(a2); let w1 = words1(splat(v19 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<1, 2>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<1, 2>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

