//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3c7b19a094d2dc5(cx: Cx) {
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
	i9986767bf5784e74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3e236184c4d70a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i42fbd012cc59d9db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if44e611a4e55f3ae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v1 = k;
		v11 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = lda_u32(add64(a0, splat64(324u64 as u64)), v20);
			v34 = lda_u32(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4531b67a574431f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 7] != 0);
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
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4738f84e74a54bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i364385105e38803d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if48e2bf030296a06(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if498b3da11db8faf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ib5a2e03301e7cc3b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i90bf819ab7ad78fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if49bf8a39e6a1518(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v55: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, 0u32);
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(splat(v34 as u32), v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, splat64((((v34 as u64)).wrapping_mul(4u64)) as u64));
						v50 = lda_u8(add64(a0, splat64(((v23.wrapping_add(8u32).wrapping_add(v34) as u64)) as u64)), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v55 = v34.wrapping_add(1u32);
							(v33, v34) = (v39, v55);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4cd7c8d32ed34cc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i12a9f70c9feeb5cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if52e371d20050f12(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v47: i64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v76: bool;
	let mut v78: u32;
	let mut v88: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v102: bool;
	let mut v120: u32;
	let mut v123: i64;
	let mut v126: i32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: i64;
	let mut v139: i32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: i64;
	let mut v149: i32;
	let mut v153: u32;
	let mut v104: u32;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v268: R<1>;
	let mut v160: u32;
	let mut v163: i64;
	let mut v166: i32;
	let mut v170: u32;
	let mut v265: u32;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v112: u32;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v210: R<1>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v342: u32;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: bool;
	let mut v348: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v352: R<1>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u32;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: u64;
	let mut v418: u64;
	let mut v421: i64;
	let mut v423: i64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v231: u32;
	let mut v431: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v358: R<1>;
	let mut v434: R<2>;
	let mut v438: bool;
	let mut v502: bool;
	let mut v819: u32;
	let mut v836: u32;
	let mut v837: u32;
	let mut v838: u64;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u32;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v847: u32;
	let mut v848: u64;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: bool;
	let mut v223: u32;
	let mut v361: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v441: u64;
	let mut v444: u64;
	let mut v446: u64;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u32;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u64;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v871: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v873: bool;
	let mut v366: R<1>;
	let mut v504: R<2>;
	let mut v514: R<2>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u64;
	let mut v512: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v881: u32;
	let mut v883: u32;
	let mut v886: u32;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v896: u64;
	let mut v898: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v937: u32;
	let mut v902: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v905: u32;
	let mut v907: u32;
	let mut v909: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v918: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v928: u64;
	let mut v930: bool;
	let mut v934: R<1>;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v532: bool;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v690: u64;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v566: u64;
	let mut v568: u32;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v654: u32;
	let mut v586: u32;
	let mut v587: u32;
	let mut v593: u32;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u64;
	let mut v602: u64;
	let mut v606: u32;
	let mut v627: R<2>;
	let mut v637: R<2>;
	let mut v629: u64;
	let mut v630: u64;
	let mut v631: u64;
	let mut v632: u64;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v648: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v47 = 0i64;
		v48 = 0u64;
		v52 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v53 = a0.wrapping_add(240u64);
		v54 = (((v53 as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v68 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v54.wrapping_add(((v56 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v54.wrapping_add(((v56.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v76 = (0u32 < v58);
		if v76 {
			v78 = 0u32;
			'l3: loop {
				v88 = 0u32;
				'l5: loop {
					'b16: {
						v89 = (cx.fp as u64).wrapping_add(12544);
						icf702d26895f444c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v53, v78, v88);
						v91 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 32);
						v93 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v53 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
						v95 = (cx.fp as u64).wrapping_add(57392);
						v96 = (((v95 as u64)) as *const u32).read_unaligned();
						ib36cb83d0d37a850(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v89, v96.wrapping_add(2u32.wrapping_mul(v78).wrapping_add(v88).wrapping_mul(128u32)));
						v102 = any(&v9);
						if v102 {
							v104 = v88.wrapping_add(1u32);
							if v102 {
								if ((v104 < 2u32)) {
									v88 = v104;
									continue 'l5;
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
					if v102 {
						v112 = v78.wrapping_add(1u32);
						if v102 {
							if ((v112 < v58)) {
								v78 = v112;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v81 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v82 = (v81 as u32);
	if ((v60 == 2u32)) {
		v120 = v82.wrapping_add(8u32);
		v123 = (((v120 & ((!3u32)))) as i64);
		v126 = (((a1.wrapping_add(((v120 as u64))) as u64)) as *const i32).read_unaligned();
		v130 = (v123.wrapping_add((((v126 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v62)) {
			(v156, v157) = (0u32, v20);
			'l17: loop {
				'b33: {
					v160 = v130.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v163 = (((v160 & ((!7u32)))) as i64);
					v166 = (((a1.wrapping_add(((v160 as u64))) as u64)) as *const i32).read_unaligned();
					v170 = (v163.wrapping_add((((v166 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v64)) {
						(v175, v176) = (0u32, v157);
						'l32: loop {
							'b52: {
								v178 = v170.wrapping_add(v175.wrapping_mul(64u32));
								v179 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v53 as u64) as *const u8, (v179 as u64) as *mut u8, 104);
								v181 = (cx.fp as u64).wrapping_add(57384);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v183 = (cx.fp as u64).wrapping_add(57440);
								v184 = (((v183 as u64)) as *const u32).read_unaligned();
								v190 = v182.wrapping_add(v156.wrapping_mul(v184).wrapping_add(v175).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v191 = (cx.fp as u64).wrapping_add(67840);
								id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v54, v190);
								v193 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(59904);
								i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v191, 4294967295u32);
								v197 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v197 as u64) as *const u8, (v195 as u64) as *mut u8, 248);
								v199 = (cx.fp as u64).wrapping_add(57856);
								iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v195);
								v201 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v199 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v53, v178, v205, 0u32, v156, 0u32, v175, a2);
								if ((!v207)) {
									v216 = orr_r(v176, v9);
									v219 = v216;
									break 'b52;
								} else {
									v219 = v176;
									break 'b52;
								}
							}
							v220 = bic_r(v9, v219);
							v221 = any(&v220);
							if v221 {
								v223 = v175.wrapping_add(1u32);
								if v221 {
									if ((v223 < v64)) {
										(v175, v176) = (v223, v219);
										continue 'l32;
									} else {
										v210 = v219;
										break 'b33;
									}
								} else {
									v210 = v219;
									break 'b33;
								}
							} else {
								v210 = v219;
								break 'b33;
							}
						}
					} else {
						v210 = v157;
						break 'b33;
					}
				}
				v211 = bic_r(v9, v210);
				v212 = any(&v211);
				if v212 {
					v231 = v156.wrapping_add(1u32);
					if v212 {
						if ((v231 < v62)) {
							(v156, v157) = (v231, v210);
							continue 'l17;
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
	} else {
		'b19: {
			v133 = v82.wrapping_add(32u32);
			v134 = (!7u32);
			v136 = (((v133 & v134)) as i64);
			v139 = (((a1.wrapping_add(((v133 as u64))) as u64)) as *const i32).read_unaligned();
			v143 = (v136.wrapping_add((((v139 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v144 = v82.wrapping_add(40u32);
			v146 = (((v144 & v134)) as i64);
			v149 = (((a1.wrapping_add(((v144 as u64))) as u64)) as *const i32).read_unaligned();
			v153 = (v146.wrapping_add((((v149 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v62)) {
				(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat64(v47 as u64), splat64(v47 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v265 = v143.wrapping_add(v240.wrapping_mul(136u32));
						if ((v60 == 3u32)) {
							'b46: {
								v300 = v58.wrapping_add(v240);
								v301 = (cx.fp as u64).wrapping_add(13568);
								v302 = (cx.fp as u64).wrapping_add(57344);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v304 = (cx.fp as u64).wrapping_add(57384);
								v305 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v306 = (cx.fp as u64).wrapping_add(57440);
								v307 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v313 = v305.wrapping_add(v240.wrapping_mul(v307).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v314 = bsl_r(v239, splat(v313 as u32), v241);
								v315 = v313;
								v316 = (cx.fp as u64).wrapping_add(17664);
								id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v54, v315);
								v318 = (cx.fp as u64).wrapping_add(60928);
								if any(&v239) { core::ptr::copy((v318 as u64) as *const u8, (v316 as u64) as *mut u8, 88); }
								v320 = v62.wrapping_add(v300);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v322 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = v322.wrapping_add(v320.wrapping_mul(v323).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v330 = bsl_r(v239, splat(v329 as u32), v242);
								v331 = v329;
								v335 = (((base_on(&v239, (v54.wrapping_add(((v331.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v336 = (cx.fp as u64).wrapping_add(15616);
								ifc74005e0c448dad(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v316, v335);
								v338 = (cx.fp as u64).wrapping_add(80896);
								if any(&v239) { core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 64); }
								if any(&v239) { core::ptr::copy((v336 as u64) as *const u8, (v301 as u64) as *mut u8, 64); }
								v342 = (((base_on(&v239, (v336.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v343 = bsl_r(v239, splat(v342 as u32), v243);
								v344 = v265.wrapping_add(8u32);
								v345 = v342;
								v346 = (v345 == 5u32);
								if v346 {
									v350 = bsl_r(v239, splat(2u32 as u32), v244);
									v354 = v350;
									break 'b46;
								} else {
									v352 = bsl_r(v239, splat(0u32 as u32), v244);
									v354 = v352;
									break 'b46;
								}
							}
							'b67: {
								if v346 {
									v356 = bsl_r(v239, splat(v300 as u32), v245);
									v360 = v356;
									break 'b67;
								} else {
									v358 = bsl_r(v239, splat(0u32 as u32), v245);
									v360 = v358;
									break 'b67;
								}
							}
							v361 = (words1(v354)[first(&v239) & 7] as u32);
							v362 = (words1(v360)[first(&v239) & 7] as u32);
							v363 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a1, v53, v344, v301, v361, v240, v362, 0u32, a2);
							if ((!v363)) {
								v366 = orr_r(v246, v239);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v366, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						} else {
							v348 = any(&v239);
							if v348 {
								'b59: {
									v369 = (cx.fp as u64).wrapping_add(13312);
									v370 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v372 = (cx.fp as u64).wrapping_add(57384);
									v373 = (((v372 as u64)) as *const u32).read_unaligned();
									v374 = (cx.fp as u64).wrapping_add(57440);
									v375 = (((v374 as u64)) as *const u32).read_unaligned();
									v381 = v373.wrapping_add(v240.wrapping_mul(v375).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v382 = bsl_r(v239, splat(v381 as u32), v247);
									v383 = v381;
									v384 = (cx.fp as u64).wrapping_add(67840);
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v54, v383);
									v386 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
									v388 = (cx.fp as u64).wrapping_add(59904);
									i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v384, 4294967295u32);
									v390 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
									v392 = (cx.fp as u64).wrapping_add(57856);
									iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v388);
									v394 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									v396 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
									v398 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v396 as u64) as *const u8, (v398 as u64) as *mut u8, 64);
									core::ptr::copy((v398 as u64) as *const u8, (v369 as u64) as *mut u8, 64);
									v401 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v369 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
									v403 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v369 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v406 = (((v372 as u64)) as *const u32).read_unaligned();
									v407 = (((v374 as u64)) as *const u32).read_unaligned();
									v413 = v406.wrapping_add(v240.wrapping_mul(v407).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v414 = bsl_r(v239, splat(v413 as u32), v248);
									v415 = v413;
									v416 = (cx.fp as u64).wrapping_add(25344);
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v54, v415);
									v418 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v418 as u64) as *const u8, (v416 as u64) as *mut u8, 88);
									v421 = (((v416.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v423 = (((v416.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v424 = bsl_w(v239, splat64(v421 as u64), v249);
									v425 = bsl_w(v239, splat64(v423 as u64), v250);
									v426 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v52, v62, v240);
									if ((v66 > 16u32)) {
										v431 = (words1(ge64s(v425, v424))[first(&v239) & 7] != 0);
										if v431 {
											v434 = v425;
											v438 = (words1(ge64(sub64(v434, v424), splat64(262144u64 as u64)))[first(&v239) & 7] != 0);
											if v438 {
												'b91: {
													v441 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v441 as u64) as *mut u8, 0, 12);
													(((v441 as u64)) as *mut u32).write_unaligned(1u32);
													v444 = (cx.fp as u64).wrapping_add(28932);
													(((v444 as u64)) as *mut u32).write_unaligned(3u32);
													v446 = (cx.fp as u64).wrapping_add(28936);
													(((v446 as u64)) as *mut u32).write_unaligned(4u32);
													v448 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(3u32);
													v451 = (cx.fp as u64).wrapping_add(29444);
													(((v451 as u64)) as *mut u32).write_unaligned(4u32);
													v453 = (cx.fp as u64).wrapping_add(29448);
													(((v453 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v456 = (((v372 as u64)) as *const u32).read_unaligned();
													v457 = (((v374 as u64)) as *const u32).read_unaligned();
													v463 = v456.wrapping_add(v240.wrapping_mul(v457).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v464 = bsl_r(v239, splat(v463 as u32), v251);
													v465 = v463;
													v466 = (cx.fp as u64).wrapping_add(40192);
													i0a4251d2a3182ea4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a0, v240, 0u32, v66, v465);
													v468 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v468 as u64) as *const u8, (v466 as u64) as *mut u8, 88);
													v470 = (cx.fp as u64).wrapping_add(32256);
													i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v466, 4294967295u32);
													v472 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v472 as u64) as *const u8, (v470 as u64) as *mut u8, 248);
													v474 = (cx.fp as u64).wrapping_add(30208);
													iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v470);
													v476 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v476 as u64) as *const u8, (v474 as u64) as *mut u8, 64);
													v478 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v474 as u64) as *const u8, (v478 as u64) as *mut u8, 64);
													v480 = (((v478 as u64)) as *const u32).read_unaligned();
													if ((v480 == 0u32)) {
														v504 = bsl_w(v239, splat64(0u64 as u64), v252);
														v514 = v504;
														break 'b91;
													} else {
														v506 = (cx.fp as u64).wrapping_add(57392);
														v507 = (((v506 as u64)) as *const u64).read_unaligned();
														v508 = (cx.fp as u64).wrapping_add(57400);
														v509 = (((v508 as u64)) as *const u64).read_unaligned();
														v512 = bsl_w(v239, splat64(8u64.wrapping_mul(v507.wrapping_add(v509)) as u64), v252);
														v514 = v512;
														break 'b91;
													}
												}
												'b105: {
													v515 = bsl_w(v239, v514, v253);
													v516 = add64(v515, splat64(128u64 as u64));
													v517 = (v426 != 0u32);
													if v517 {
														v519 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a0, v240, v66);
														v520 = bsl_r(v239, splat(if v519 { u32::MAX } else { 0 }), splat(if v517 { u32::MAX } else { 0 }));
														v523 = v520;
														break 'b105;
													} else {
														v523 = splat(if v517 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v348 {
														(v525, v526, v527, v528, v529, v530, v531) = (v239, 0u32, v254, v255, v256, v516, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v532 = (v526 > 0u32);
																if v532 {
																	v544 = bsl_r(v525, splat(if ((v426 == 0u32)) { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																	v547 = v544;
																	break 'b118;
																} else {
																	v547 = splat(if v532 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v548 = v547;
																v549 = bic_r(v525, v548);
																v550 = (v526 == 1u32);
																if v550 {
																	v553 = bsl_r(v549, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 }), splat(if v550 { u32::MAX } else { 0 }));
																	v556 = v553;
																	break 'b125;
																} else {
																	v556 = splat(if v550 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v559 = orr_r(v547, and_r(v556, v523));
																v560 = and_r(v525, v559);
																v561 = bic_r(v525, v560);
																v562 = bic_r(v561, v246);
																v563 = any(&v562);
																if v563 {
																	'b136: {
																		v566 = ((v526 as u64)).wrapping_mul(4u64);
																		v568 = (((v441.wrapping_add(v566) as u64)) as *const u32).read_unaligned();
																		if v563 {
																			v620 = v448.wrapping_add(v566);
																			v621 = (((v620 as u64)) as *const u32).read_unaligned();
																			if ((v568 < v621)) {
																				(v579, v580, v581, v582, v583, v584) = (v562, v568, v527, v528, v529, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v579) { core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104); }
																						v586 = (((base_on(&v579, (v372 as u64)) as u64)) as *const u32).read_unaligned();
																						v587 = (((base_on(&v579, (v374 as u64)) as u64)) as *const u32).read_unaligned();
																						v593 = v586.wrapping_add(v240.wrapping_mul(v587).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v580).wrapping_mul(128u32));
																						v594 = bsl_r(v579, splat(v593 as u32), v581);
																						v595 = v593;
																						v596 = (cx.fp as u64).wrapping_add(54016);
																						i0a4251d2a3182ea4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, a0, v240, v580, v66, v595);
																						if any(&v579) { core::ptr::copy((v468 as u64) as *const u8, (v596 as u64) as *mut u8, 88); }
																						v599 = (cx.fp as u64).wrapping_add(46080);
																						i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, v596, 4294967295u32);
																						if any(&v579) { core::ptr::copy((v472 as u64) as *const u8, (v599 as u64) as *mut u8, 248); }
																						v602 = (cx.fp as u64).wrapping_add(44032);
																						iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, v599);
																						if any(&v579) { core::ptr::copy((v476 as u64) as *const u8, (v602 as u64) as *mut u8, 64); }
																						if any(&v579) { core::ptr::copy((v602 as u64) as *const u8, (v478 as u64) as *mut u8, 64); }
																						v606 = (((base_on(&v579, (v478 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v606 == 0u32)) {
																							v627 = bsl_w(v579, splat64(0u64 as u64), v582);
																							v637 = v627;
																							break 'b146;
																						} else {
																							v629 = (cx.fp as u64).wrapping_add(57392);
																							v630 = (((base_on(&v579, (v629 as u64)) as u64)) as *const u64).read_unaligned();
																							v631 = (cx.fp as u64).wrapping_add(57400);
																							v632 = (((base_on(&v579, (v631 as u64)) as u64)) as *const u64).read_unaligned();
																							v635 = bsl_w(v579, splat64(8u64.wrapping_mul(v630.wrapping_add(v632)) as u64), v582);
																							v637 = v635;
																							break 'b146;
																						}
																					}
																					v638 = bsl_w(v579, v637, v583);
																					v641 = bsl_w(v579, add64(v584, add64(v638, splat64(128u64 as u64))), v584);
																					v642 = bic_r(v579, v246);
																					v643 = any(&v642);
																					if v643 {
																						v645 = v580.wrapping_add(1u32);
																						if v643 {
																							v648 = (((v620 as u64)) as *const u32).read_unaligned();
																							if ((v645 < v648)) {
																								(v579, v580, v581, v582, v583, v584) = (v642, v645, v594, v637, v638, v641);
																								continue 'l139;
																							} else {
																								(v609, v610, v611, v612) = (v641, v594, v637, v638);
																								break 'b136;
																							}
																						} else {
																							(v609, v610, v611, v612) = (v641, v594, v637, v638);
																							break 'b136;
																						}
																					} else {
																						(v609, v610, v611, v612) = (v641, v594, v637, v638);
																						break 'b136;
																					}
																				}
																			} else {
																				(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																				break 'b136;
																			}
																		} else {
																			(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																			break 'b136;
																		}
																	}
																	v613 = bic_r(v562, v246);
																	v615 = lt64(v609, v530);
																	v616 = and_r(v613, v615);
																	v617 = bsl_w(v616, v609, v530);
																	v618 = bsl_r(v616, splat(v526 as u32), v531);
																	(v571, v572, v573, v574, v575) = (v610, v611, v612, v617, v618);
																	break 'b133;
																} else {
																	(v571, v572, v573, v574, v575) = (v527, v528, v529, v530, v531);
																	break 'b133;
																}
															}
															v576 = bic_r(v525, v246);
															v577 = any(&v576);
															if v577 {
																v654 = v526.wrapping_add(1u32);
																if v577 {
																	if ((v654 < 3u32)) {
																		(v525, v526, v527, v528, v529, v530, v531) = (v576, v654, v571, v572, v573, v574, v575);
																		continue 'l112;
																	} else {
																		(v534, v535, v536, v537) = (v575, v571, v572, v573);
																		break 'b113;
																	}
																} else {
																	(v534, v535, v536, v537) = (v575, v571, v572, v573);
																	break 'b113;
																}
															} else {
																(v534, v535, v536, v537) = (v575, v571, v572, v573);
																break 'b113;
															}
														}
													} else {
														(v534, v535, v536, v537) = (splat(3u32 as u32), v254, v255, v256);
														break 'b113;
													}
												}
												v538 = bic_r(v239, v246);
												v539 = any(&v538);
												if v539 {
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v663 = (((v372 as u64)) as *const u32).read_unaligned();
													v664 = (((v374 as u64)) as *const u32).read_unaligned();
													v670 = v663.wrapping_add(v240.wrapping_mul(v664).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v671 = bsl_r(v538, splat(v670 as u32), v257);
													v672 = v670;
													v676 = (((v54.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v534, splat(3u32 as u32));
													v679 = ceq_r(v534, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v686 = and_r(v538, v685);
													v687 = any(&v686);
													if v687 {
														'b126: {
															v690 = (cx.fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v441 as u64), mul64(cat_w(v534, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
															v696 = (((v372 as u64)) as *const u32).read_unaligned();
															v697 = (((v374 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(splat(v240.wrapping_mul(v697).wrapping_add(0u32).wrapping_mul(6u32) as u32), v694), splat(128u32 as u32))), v258);
															v705 = (words1(v704)[first(&v686) & 7] as u32);
															id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v54, v705);
															core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
															i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v384, 4294967295u32);
															core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
															iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v388);
															core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
															core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
															v713 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v396 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (cx.fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v259);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v719, v534), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
																v727 = (((v372 as u64)) as *const u32).read_unaligned();
																v728 = (((v374 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(splat(v240.wrapping_mul(v728).wrapping_add(0u32).wrapping_mul(6u32) as u32), v725), splat(128u32 as u32))), v260);
																v736 = (words1(v735)[first(&v719) & 7] as u32);
																id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v54, v736);
																core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
																i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v384, 4294967295u32);
																core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
																iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v388);
																core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
																core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
																v744 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v396 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b126;
															} else {
																(v749, v750) = (v720, v260);
																break 'b126;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 7] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words1(cne_r(v534, splat(1u32 as u32)))[first(&v686) & 7] != 0);
														v754 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v690, v716, v753);
														v755 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v369, v369, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v261));
															v762 = (words1(v761)[first(&v686) & 7] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v534, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v262));
															v770 = (words1(v769)[first(&v686) & 7] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v263);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v441 as u64))), ix_on(v719, v534), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words1(v777)[first(&v686) & 7] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, v763, v771, v773, v779, v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v761, v769, v777);
															break 'b59;
														} else {
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v261, v262, v263);
															break 'b59;
														}
													} else {
														(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v258, v259, v260, v261, v262, v263);
														break 'b59;
													}
												} else {
													(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v257, v258, v259, v260, v261, v262, v263);
													break 'b59;
												}
											} else {
												(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
												break 'b59;
											}
										} else {
											(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
											break 'b59;
										}
									} else {
										(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
										break 'b59;
									}
								}
								v502 = any(&v484);
								if v502 {
									(((a1.wrapping_add(((v265.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v485)[last(&v484)] as u32));
									(((a1.wrapping_add(((v265.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v486)[last(&v484)] as u32));
									v790 = v265.wrapping_add(8u32);
									v791 = (words1(v487)[first(&v484) & 7] as u32);
									v792 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v484, a1, v53, v790, v401, 0u32, v240, v791, 0u32, a2);
									v794 = ceq_r(v792, R([vdupq_n_u32(0); 1]));
									v795 = and_r(v484, v794);
									v796 = orr_r(v246, v795);
									v797 = bic_r(v484, v796);
									v798 = any(&v797);
									if v798 {
										'b100: {
											v801 = cne_r(v485, splat(0u32 as u32));
											v802 = v801;
											v803 = and_r(v797, v802);
											v804 = any(&v803);
											if v804 {
												v807 = v265.wrapping_add(72u32);
												v808 = (words1(v488)[first(&v803) & 7] as u32);
												v809 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v803, a1, v53, v807, v403, 0u32, v240, v808, 0u32, a2);
												v811 = bsl_r(v803, ceq_r(v809, R([vdupq_n_u32(0); 1])), v801);
												v814 = v811;
												break 'b100;
											} else {
												v814 = v801;
												break 'b100;
											}
										}
										v815 = v814;
										v816 = and_r(v797, v815);
										v817 = orr_r(v796, v816);
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v817, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									} else {
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v796, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									}
								} else {
									(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
									break 'b49;
								}
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						}
					}
					v297 = bic_r(v239, v274);
					v298 = any(&v297);
					if v298 {
						v819 = v240.wrapping_add(1u32);
						if v298 {
							if ((v819 < v62)) {
								(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v297, v819, v275, v276, v277, v278, v279, v274, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296);
								continue 'l18;
							} else {
								v268 = v274;
								break 'b19;
							}
						} else {
							v268 = v274;
							break 'b19;
						}
					} else {
						v268 = v274;
						break 'b19;
					}
				}
			} else {
				v268 = v20;
				break 'b19;
			}
		}
		v269 = bic_r(v9, v268);
		v270 = any(&v269);
		if v270 {
			if v270 {
				if v76 {
					(v829, v830, v831, v832, v833, v834) = (v269, 0u32, splat(v19 as u32), v268, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v836 = v153.wrapping_add(v830.wrapping_mul(200u32));
							v837 = v836.wrapping_add(8u32);
							v838 = (cx.fp as u64).wrapping_add(57344);
							if any(&v829) { core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104); }
							v840 = (cx.fp as u64).wrapping_add(57392);
							v841 = (((base_on(&v829, (v840 as u64)) as u64)) as *const u32).read_unaligned();
							v842 = 2u32.wrapping_mul(v830);
							v845 = v841.wrapping_add(v842.wrapping_add(0u32).wrapping_mul(128u32));
							v846 = bsl_r(v829, splat(v845 as u32), v831);
							v847 = v845;
							v848 = (cx.fp as u64).wrapping_add(67840);
							id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v847);
							v850 = (cx.fp as u64).wrapping_add(76288);
							if any(&v829) { core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88); }
							v852 = (cx.fp as u64).wrapping_add(59904);
							i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
							v854 = (cx.fp as u64).wrapping_add(88064);
							if any(&v829) { core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248); }
							v856 = (cx.fp as u64).wrapping_add(57856);
							iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
							v858 = (cx.fp as u64).wrapping_add(85504);
							if any(&v829) { core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64); }
							v860 = (cx.fp as u64).wrapping_add(70656);
							if any(&v829) { core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64); }
							v862 = (cx.fp as u64).wrapping_add(13312);
							if any(&v829) { core::ptr::copy((v860 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v864 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v837, v862, 1u32, v830, 0u32, 0u32, a2);
							if ((!v864)) {
								v871 = orr_r(v832, v829);
								(v875, v876, v877) = (v871, v833, v834);
								break 'b86;
							} else {
								v873 = any(&v829);
								if v873 {
									v881 = v836.wrapping_add(72u32);
									core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
									v883 = (((v840 as u64)) as *const u32).read_unaligned();
									v886 = v883.wrapping_add(v842.wrapping_add(1u32).wrapping_mul(128u32));
									v887 = bsl_r(v829, splat(v886 as u32), v833);
									v888 = v886;
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v888);
									core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
									i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
									core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
									iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
									core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
									core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
									v896 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v860 as u64) as *const u8, (v896 as u64) as *mut u8, 64);
									v898 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v881, v896, 1u32, v830, 1u32, 0u32, a2);
									if ((!v898)) {
										v902 = orr_r(v832, v829);
										(v875, v876, v877) = (v902, v887, v834);
										break 'b86;
									} else {
										if v873 {
											v905 = v836.wrapping_add(136u32);
											v907 = v62.wrapping_add(v68).wrapping_add(v830);
											core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
											v909 = (cx.fp as u64).wrapping_add(57384);
											v910 = (((v909 as u64)) as *const u32).read_unaligned();
											v911 = (cx.fp as u64).wrapping_add(57440);
											v912 = (((v911 as u64)) as *const u32).read_unaligned();
											v918 = v910.wrapping_add(v907.wrapping_mul(v912).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v919 = bsl_r(v829, splat(v918 as u32), v834);
											v920 = v918;
											id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v920);
											core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
											i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
											core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
											iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
											core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
											core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
											v928 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v860 as u64) as *const u8, (v928 as u64) as *mut u8, 64);
											v930 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v905, v928, 0u32, v907, 0u32, 0u32, a2);
											if ((!v930)) {
												v934 = orr_r(v832, v829);
												(v875, v876, v877) = (v934, v887, v919);
												break 'b86;
											} else {
												(v875, v876, v877) = (v832, v887, v919);
												break 'b86;
											}
										} else {
											(v875, v876, v877) = (v832, v887, v834);
											break 'b86;
										}
									}
								} else {
									(v875, v876, v877) = (v832, v833, v834);
									break 'b86;
								}
							}
						}
						v878 = bic_r(v829, v875);
						v879 = any(&v878);
						if v879 {
							v937 = v830.wrapping_add(1u32);
							if v879 {
								if ((v937 < v58)) {
									(v829, v830, v831, v832, v833, v834) = (v878, v937, v846, v875, v876, v877);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5ac9218dbbf2fae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = iaa04cdd564fd0172(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = iaa04cdd564fd0172(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5b40882e20eb109(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words1(v114)[first(&v53) & 7] != 0);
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
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5d4a3845cfba637(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v107: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v115: bool;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v102: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v129: u64;
	let mut v135: i32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v94: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v194: R<1>;
	let mut v160: i64;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v188: u32;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v219: bool;
	let mut v180: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v289: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v281: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b21: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b21;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b21;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b14: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l13: loop {
					'b24: {
						v115 = any(&v109);
						if v115 {
							v123 = clt_r(splat(v110 as u32), a3);
							v124 = and_r(v109, v123);
							v125 = any(&v124);
							if v125 {
								'b34: {
									v129 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v135 = (((a2.wrapping_add(((v129.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v136 = bsl_r(v124, splat(v135 as u32), v111);
									v137 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v136.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									if v125 {
										(v140, v141, v142, v143) = (v124, v137, 0u32, v112);
										'l33: loop {
											'b45: {
												v144 = v141;
												v145 = and_r(v140, v144);
												v146 = any(&v145);
												if v146 {
													v160 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v145, a2, v110, v142);
													v162 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v163 = 8u32.wrapping_mul(v142);
													v164 = add_r(v162, splat(v163 as u32));
													v167 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v164), 1);
													v169 = bsl_w(v145, v167, v143);
													v171 = bsl_r(v145, eq64(splat64(v160 as u64), v169), v141);
													(v174, v175) = (v171, v169);
													break 'b45;
												} else {
													(v174, v175) = (v141, v143);
													break 'b45;
												}
											}
											v176 = bsl_r(v140, v174, v141);
											v177 = bic_r(v140, v113);
											v178 = any(&v177);
											if v178 {
												v180 = v142.wrapping_add(1u32);
												if v178 {
													if ((v180 < 4u32)) {
														(v140, v141, v142, v143) = (v177, v176, v180, v175);
														continue 'l33;
													} else {
														(v148, v149) = (v176, v175);
														break 'b34;
													}
												} else {
													(v148, v149) = (v176, v175);
													break 'b34;
												}
											} else {
												(v148, v149) = (v176, v175);
												break 'b34;
											}
										}
									} else {
										(v148, v149) = (v137, v112);
										break 'b34;
									}
								}
								v150 = bic_r(v124, v113);
								v151 = v148;
								v152 = and_r(v150, v151);
								v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v114);
								v154 = orr_r(v113, v152);
								v155 = bic_r(v124, v154);
								v156 = any(&v155);
								if v156 {
									v188 = v110.wrapping_add(1u32);
									(v109, v110, v111, v112, v113, v114) = (v155, v188, v136, v149, v154, v153);
									continue 'l13;
								} else {
									(v117, v118) = (v154, v153);
									break 'b24;
								}
							} else {
								(v117, v118) = (v113, v114);
								break 'b24;
							}
						} else {
							(v117, v118) = (v113, v114);
							break 'b24;
						}
					}
					v119 = bic_r(v33, v117);
					v120 = any(&v119);
					if v120 {
						if ((a4 == 4294967295u32)) {
							v194 = bsl_r(v119, splat(if true { u32::MAX } else { 0 }), v118);
							v107 = v194;
							break 'b14;
						} else {
							if v120 {
								v197 = fla((cx.fp as u64).wrapping_add(6912), 352);
								v199 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v200 = add_r(v199, splat(0u32 as u32));
								v203 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v200), 1);
								v204 = v203;
								v205 = fla((cx.fp as u64).wrapping_add(18176), 352);
								i0c01ab3a37476cc7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v119, a0, splat(a4 as u32), 0u32, v204);
								v207 = fla((cx.fp as u64).wrapping_add(59904), 352);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v119, 352);
								cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v119, 352);
								v210 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v119, v197);
								(v213, v214, v215, v216, v217, v218) = (v119, v210, splat64(v19 as u64), splat64(v19 as u64), v117, v118);
								'l46: loop {
									'b55: {
										v219 = any(&v213);
										if v219 {
											v227 = cne_r(v214, splat(4294967295u32 as u32));
											v228 = and_r(v213, v227);
											v229 = any(&v228);
											if v229 {
												'b61: {
													if v229 {
														(v234, v235, v236, v237, v238) = (v228, splat(if true { u32::MAX } else { 0 }), 1u32, v215, v216);
														'l60: loop {
															'b66: {
																v239 = v235;
																v240 = and_r(v234, v239);
																v241 = any(&v240);
																if v241 {
																	v256 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, a0, a4, v214);
																	v257 = fla((cx.fp as u64).wrapping_add(37120), 80);
																	if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, a0, v256);
																	v259 = fla((cx.fp as u64).wrapping_add(49152), 80);
																	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v240, 80);
																	v261 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, v257, v214, splat(v236 as u32));
																	v262 = bsl_w(v240, v261, v237);
																	v263 = 8u32.wrapping_mul(v236);
																	v264 = add_r(v199, splat(v263 as u32));
																	v267 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v240, v264), 1);
																	v269 = bsl_w(v240, v267, v238);
																	v271 = bsl_r(v240, eq64(v262, v269), v235);
																	(v274, v275, v276) = (v271, v262, v269);
																	break 'b66;
																} else {
																	(v274, v275, v276) = (v235, v237, v238);
																	break 'b66;
																}
															}
															v277 = bsl_r(v234, v274, v235);
															v278 = bic_r(v234, v217);
															v279 = any(&v278);
															if v279 {
																v281 = v236.wrapping_add(1u32);
																if v279 {
																	if ((v281 < 4u32)) {
																		(v234, v235, v236, v237, v238) = (v278, v277, v281, v275, v276);
																		continue 'l60;
																	} else {
																		(v243, v244, v245) = (v277, v275, v276);
																		break 'b61;
																	}
																} else {
																	(v243, v244, v245) = (v277, v275, v276);
																	break 'b61;
																}
															} else {
																(v243, v244, v245) = (v277, v275, v276);
																break 'b61;
															}
														}
													} else {
														(v243, v244, v245) = (splat(if true { u32::MAX } else { 0 }), v215, v216);
														break 'b61;
													}
												}
												v246 = bic_r(v228, v217);
												v247 = v243;
												v248 = and_r(v246, v247);
												v249 = bsl_r(v248, splat(if false { u32::MAX } else { 0 }), v218);
												v250 = orr_r(v217, v248);
												v251 = bic_r(v228, v250);
												v252 = any(&v251);
												if v252 {
													v289 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v251, v197);
													(v213, v214, v215, v216, v217, v218) = (v251, v289, v244, v245, v250, v249);
													continue 'l46;
												} else {
													(v221, v222) = (v250, v249);
													break 'b55;
												}
											} else {
												(v221, v222) = (v217, v218);
												break 'b55;
											}
										} else {
											(v221, v222) = (v217, v218);
											break 'b55;
										}
									}
									v223 = bic_r(v119, v221);
									v224 = bsl_r(v223, splat(if true { u32::MAX } else { 0 }), v222);
									v107 = v224;
									break 'b14;
								}
							} else {
								v107 = v118;
								break 'b14;
							}
						}
					} else {
						v107 = v118;
						break 'b14;
					}
				}
			} else {
				v107 = v32;
				break 'b14;
			}
		}
		return v107;
	}
}

/// `merge_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e00c51dce4c48c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = ie389bf7309e1aaf7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e611c8399021d5(cx: Cx) {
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
	i91be8ac008f06111(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6604dbecc0bd645(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i91c6d6be14129ebd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = (cx.fp as u64).wrapping_add(14592);
			if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = (cx.fp as u64).wrapping_add(26624);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v24 = i4b91373c10531201(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, a5);
			icb6224b56b04fbfc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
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

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if68a1c88ff96cf26(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = ieef0ac403bdfc1d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if721e46bbddc5f7f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

