//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i866d14dfba84e09e(cx: Cx) {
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
	i4f6780b65077b743(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b14dec61ee0335(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86cefd7ae72db4d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i90b0f0b30e759dfe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f8c442b03c1f39(cx: Cx) {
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
	i240915d189f660ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i871bb490f46b2726(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<1>;
	let mut v192: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: bool;
	let mut v198: u32;
	let mut v199: bool;
	let mut v203: bool;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v248: bool;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v235: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v250: R<1>;
	let mut v239: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v254: bool;
	let mut v242: R<1>;
	let mut v272: R<1>;
	let mut v275: u32;
	let mut v282: u32;
	let mut v277: u32;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v321: u64;
	let mut v322: R<1>;
	let mut v291: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v328: u32;
	let mut v329: u32;
	let mut v296: bool;
	let mut v332: u32;
	let mut v333: u32;
	let mut v547: R<1>;
	let mut v548: u32;
	let mut v549: u32;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v550: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v342: u64;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: R<2>;
	let mut v350: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v318: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v359: R<2>;
	let mut v364: R<1>;
	let mut v365: u32;
	let mut v362: R<2>;
	let mut v402: R<1>;
	let mut v403: u32;
	let mut v566: u64;
	let mut v567: u32;
	let mut v568: u64;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v573: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v574: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: u32;
	let mut v380: R<1>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v389: R<2>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v581: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v585: R<1>;
	let mut v586: u32;
	let mut v599: R<1>;
	let mut v633: R<2>;
	let mut v522: u64;
	let mut v523: u32;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v606: R<1>;
	let mut v607: u32;
	let mut v609: R<2>;
	let mut v636: R<1>;
	let mut v637: u32;
	let mut v650: R<1>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: u32;
	let mut v536: u32;
	let mut v537: u32;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v614: u32;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v779: u64;
	let mut v780: u32;
	let mut v781: u64;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: u32;
	let mut v659: u32;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v789: R<2>;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v793: u32;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v503: u32;
	let mut v478: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v487: R<2>;
	let mut v491: u32;
	let mut v796: u32;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v494: u32;
	let mut v495: u32;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: u32;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v709: R<1>;
	let mut v514: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v707: R<1>;
	let mut v710: R<2>;
	let mut v711: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v760: u32;
	let mut v735: R<2>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v744: R<2>;
	let mut v748: u32;
	let mut v724: u32;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v751: u32;
	let mut v752: u32;
	let mut v755: u64;
	let mut v756: u32;
	let mut v758: u32;
	let mut v771: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v48 = 0u32;
		v51 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v91 = (cx.fp as u64 + 47616);
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v14, v12, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v14, v12, v94);
			v102 = v10.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v11.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v13.wrapping_add(v111);
			v113 = v14.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v41.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words1(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words1(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = (cx.fp as u64 + 29184);
				{ let f = [(v105 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v160 as u64) as *mut u8, 32); }
				v163 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v88, v163);
				v165 = (cx.fp as u64 + 29192);
				v166 = (((v165 as u64)) as *const u64).read_unaligned();
				v168 = v164.wrapping_add(((v166 as u64)));
				v170 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v88, v170);
				v172 = (cx.fp as u64 + 30720);
				{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v172 as u64) as *mut u8, 176); }
				v174 = (cx.fp as u64 + 36352);
				{ let f = [(v160 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v174 as u64) as *mut u8, 32); }
				v176 = (((v174 as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v178 = (cx.fp as u64 + 36380);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				if ((v179 != 0u32)) {
					v192 = 0u32;
					break 'b28;
				} else {
					v184 = (((v168.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v186 = (((v168.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					v188 = splat(if ((v184 < v186)) { u32::MAX } else { 0 });
					v189 = bic_r(v8, v188);
					v190 = if any(&v189) { v186 } else { v184 };
					v192 = v190;
					break 'b28;
				}
			}
			'b31: {
				v193 = (cx.fp as u64 + 36376);
				v194 = (((v193 as u64)) as *const u32).read_unaligned();
				v195 = (v194 != 0u32);
				if v195 {
					v201 = v195;
					break 'b31;
				} else {
					v198 = (((v178 as u64)) as *const u32).read_unaligned();
					v199 = (v198 != 0u32);
					v201 = v199;
					break 'b31;
				}
			}
			'b34: {
				if v201 {
					v203 = (v177 != 4294967295u32);
					v206 = v203;
					break 'b34;
				} else {
					v206 = v201;
					break 'b34;
				}
			}
			'b37: {
				if v206 {
					v208 = if0ebe25f14681361(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v8, v172, v177);
					v211 = v208;
					break 'b37;
				} else {
					v211 = splat(0u32 as u32);
					break 'b37;
				}
			}
			(v213, v214, v215) = (v8, v86, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v216 = any(&v213);
					if v216 {
						v219 = clt_r(v214, v211);
						v220 = and_r(v213, v219);
						v221 = any(&v220);
						if v221 {
							'b48: {
								v224 = (cx.fp as u64 + 36368);
								v225 = (((v224 as u64)) as *const u32).read_unaligned();
								v226 = (((v178 as u64)) as *const u32).read_unaligned();
								v227 = fla(cx.fp as u64 + 42496, 176);
								cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v172 as u64); 16], &v220, 176);
								if ((v226 != 0u32)) {
									v233 = i51aa05125d2556c1(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v220, v227, v177, v214, splat64(v168 as u64), v225, v226.wrapping_sub(1u32), splat64(0u64 as u64), splat(0u32 as u32));
									v237 = v233;
									break 'b48;
								} else {
									v235 = ic71dd3aaf523c7b1(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v220, v227, v177, v214, splat64(v168 as u64), v225, splat64(0u64 as u64), splat(0u32 as u32));
									v237 = v235;
									break 'b48;
								}
							}
							v239 = bsl_r(v220, add_r(v215, v237), v215);
							if v221 {
								v242 = bsl_r(v220, add_r(v214, splat(v87 as u32)), v214);
								(v213, v214, v215) = (v220, v242, v239);
								continue 'l38;
							} else {
								(v245, v246, v247) = (v8, v86, v239);
								break 'b43;
							}
						} else {
							(v245, v246, v247) = (v8, v86, v215);
							break 'b43;
						}
					} else {
						(v245, v246, v247) = (v8, v86, v215);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v248 = any(&v245);
						if v248 {
							v257 = clt_r(v246, splat(v192 as u32));
							v258 = and_r(v245, v257);
							v259 = any(&v258);
							if v259 {
								v262 = (cx.fp as u64 + 36368);
								v263 = (((v262 as u64)) as *const u32).read_unaligned();
								v264 = (cx.fp as u64 + 36372);
								v265 = (((v264 as u64)) as *const u32).read_unaligned();
								v266 = ic94564598a0c26bc(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v258, splat64(v172 as u64), v177, splat64(v168 as u64), v246, v263, v265, splat64(0u64 as u64), splat(0u32 as u32));
								v268 = bsl_r(v258, add_r(v247, v266), v247);
								if v259 {
									v272 = bsl_r(v258, add_r(v246, splat(v87 as u32)), v246);
									(v245, v246, v247) = (v258, v272, v268);
									continue 'l43;
								} else {
									v250 = v268;
									break 'b51;
								}
							} else {
								v250 = v247;
								break 'b51;
							}
						} else {
							v250 = v247;
							break 'b51;
						}
					}
					'b58: {
						v251 = and_r(v86, splat(15));
						v252 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
						v253 = v87.checked_div(16u32).unwrap_or(0);
						v254 = (v253 <= 1u32);
						if v254 {
							v275 = { let v = words1(v250); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v282 = v275;
							break 'b58;
						} else {
							'b63: {
								v277 = { let v = words1(v250); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v279 = ceq_r(v251, splat(0u32 as u32));
								v280 = any(&v279);
								if v280 {
									{ let i = words1(v252); stj_u32(v279, splat(v277 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b63;
								} else {
									break 'b63;
								}
							}
							v291 = fla(cx.fp as u64 + 44544, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
							(v294, v295) = (v8, v251);
							'l65: loop {
								'b74: {
									v296 = any(&v294);
									if v296 {
										v303 = clt_r(v295, splat(v253 as u32));
										v304 = and_r(v294, v303);
										v305 = any(&v304);
										if v305 {
											v311 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v304, v295), 4);
											v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v304, add_r(v312, v311), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v305 {
												v318 = bsl_r(v304, add_r(v295, splat(16u32 as u32)), v295);
												(v294, v295) = (v304, v318);
												continue 'l65;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									} else {
										break 'b74;
									}
								}
								v298 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
								v299 = { let v = words1(v298); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v282 = v299;
								break 'b58;
							}
						}
					}
					'b64: {
						if v117 {
							v321 = v42.wrapping_add(0u64);
							v322 = ic7b95621d69f7e22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v116, splat64(v171 as u64), v282);
							(((v321 as u64)) as *mut u32).write_unaligned((words1(v322)[last(&v116)] as u32));
							break 'b64;
						} else {
							break 'b64;
						}
					}
					'b71: {
						v328 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v329 = (words1(v211)[first(&v8)] as u32);
						if ((0u32 < v329)) {
							(v332, v333) = (0u32, 0u32);
							'l70: loop {
								'b83: {
									v334 = add_r(splat(v332 as u32), v86);
									v336 = clt_r(v334, v211);
									v337 = bic_r(v8, v336);
									v338 = any(&v336);
									if v338 {
										v342 = (cx.fp as u64 + 36368);
										v343 = (((v342 as u64)) as *const u32).read_unaligned();
										v344 = (((v178 as u64)) as *const u32).read_unaligned();
										v345 = fla(cx.fp as u64 + 42496, 176);
										cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v172 as u64); 16], &v336, 176);
										if ((v344 != 0u32)) {
											v355 = i51aa05125d2556c1(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v336, v345, v177, v334, splat64(v168 as u64), v343, v344.wrapping_sub(1u32), splat64(0u64 as u64), splat(0u32 as u32));
											v350 = v355;
											break 'b83;
										} else {
											v357 = ic71dd3aaf523c7b1(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v336, v345, v177, v334, splat64(v168 as u64), v343, splat64(0u64 as u64), splat(0u32 as u32));
											v350 = v357;
											break 'b83;
										}
									} else {
										v350 = splat(v48 as u32);
										break 'b83;
									}
								}
								'b99: {
									v351 = bsl_r(v337, splat(0u32 as u32), v350);
									v352 = fla(cx.fp as u64 + 41216, 8);
									if v254 {
										v359 = fla(cx.fp as u64 + 44544, 4);
										{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
										(v364, v365) = (v351, 1u32);
										'l90: loop {
											v366 = { let v = words1(v364); let l = words1(splat(v365 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v367 = iota(cx.lid0 % 32);
											v369 = cge_r(v367, splat(v365 as u32));
											v370 = bic_r(v8, v369);
											v371 = bsl_r(v370, v364, v366);
											v373 = cge_r(v251, splat(v365 as u32));
											v375 = bsl_r(v373, add_r(v364, v371), v364);
											v376 = v365.wrapping_shl(1u32 as u32);
											if ((v376 < 16u32)) {
												(v364, v365) = (v375, v376);
												continue 'l90;
											} else {
												v380 = { let v = words1(v375); let l = words1(splat(15u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let v: R<1> = v380; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
												v382 = fla(cx.fp as u64 + 44288, 8);
												{ let i = words1(iota(0)); stjf_u32(sub_r(v375, v351), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v385 = fla(cx.fp as u64 + 44292, 8);
												v386 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
												v387 = (((cx.fp as u64 + 44544).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v387 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v389 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v8, 8);
												break 'b99;
											}
										}
									} else {
										v362 = fla(cx.fp as u64 + 44544, 4);
										(v402, v403) = (v351, 1u32);
										'l91: loop {
											v404 = { let v = words1(v402); let l = words1(splat(v403 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v405 = iota(cx.lid0 % 32);
											v407 = cge_r(v405, splat(v403 as u32));
											v408 = bic_r(v8, v407);
											v409 = bsl_r(v408, v402, v404);
											v411 = cge_r(v251, splat(v403 as u32));
											v413 = bsl_r(v411, add_r(v402, v409), v402);
											v414 = v403.wrapping_shl(1u32 as u32);
											if ((v414 < 16u32)) {
												(v402, v403) = (v413, v414);
												continue 'l91;
											} else {
												'b108: {
													{ let v: R<1> = v413; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
													v420 = ceq_r(v251, splat(15u32 as u32));
													v421 = any(&v420);
													if v421 {
														v425 = add64(splat64(v41 as u64), mul64(cat_w(v252, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v426 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
														{ let i = words1(v252); stj_u32(v420, v426, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b149: {
													if ((v253 <= 16u32)) {
														v434 = clt_r(v251, splat(v253 as u32));
														v435 = bic_r(v8, v434);
														v439 = ld_u32(base_on(&v434, 0u64.wrapping_add((v41 as u64))), ix_on(v434, v251), 4);
														v440 = bsl_r(v435, splat(0u32 as u32), v439);
														(v448, v449) = (v440, 1u32);
														'l127: loop {
															v450 = { let v = words1(v448); let l = words1(splat(v449 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v452 = cge_r(v405, splat(v449 as u32));
															v453 = bic_r(v8, v452);
															v454 = bsl_r(v453, v448, v450);
															v456 = cge_r(v251, splat(v449 as u32));
															v458 = bsl_r(v456, add_r(v448, v454), v448);
															v459 = v449.wrapping_shl(1u32 as u32);
															if ((v459 < 16u32)) {
																(v448, v449) = (v458, v459);
																continue 'l127;
															} else {
																v463 = fla(cx.fp as u64 + 44288, 8);
																v464 = sub_r(v458, v440);
																v466 = { let v = words1(v464); let l = words1(and_r(v252, splat(15u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v467 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v466, v467), v351), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v471 = fla(cx.fp as u64 + 44292, 8);
																v472 = { let v = words1(v458); let l = words1(splat(15u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v472, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b149;
															}
														}
													} else {
														'b141: {
															if v117 {
																'b152: {
																	if v117 {
																		if ((0u32 < v253)) {
																			(v494, v495) = (0u32, 0u32);
																			'l157: loop {
																				v498 = v41.wrapping_add((((v494 as u64)).wrapping_mul(4u64)));
																				v499 = (((v498 as u64)) as *const u32).read_unaligned();
																				(((v498 as u64)) as *mut u32).write_unaligned(v495);
																				v501 = v495.wrapping_add(v499);
																				if v117 {
																					v514 = v494.wrapping_add(1u32);
																					if v117 {
																						if ((v514 < v253)) {
																							(v494, v495) = (v514, v501);
																							continue 'l157;
																						} else {
																							v503 = v501;
																							break 'b152;
																						}
																					} else {
																						v503 = v501;
																						break 'b152;
																					}
																				} else {
																					v503 = v501;
																					break 'b152;
																				}
																			}
																		} else {
																			v503 = 0u32;
																			break 'b152;
																		}
																	} else {
																		v503 = 0u32;
																		break 'b152;
																	}
																}
																(((v41.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v503);
																break 'b141;
															} else {
																break 'b141;
															}
														}
														v478 = fla(cx.fp as u64 + 44288, 8);
														v482 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v252, 4);
														v483 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v482, v483), v351), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v487 = fla(cx.fp as u64 + 44292, 8);
														v491 = (((v41.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v491 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b149;
													}
												}
												v444 = fla(cx.fp as u64 + 44288, 8);
												v445 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v8, 8);
												break 'b99;
											}
										}
									}
								}
								'b116: {
									v392 = fla(cx.fp as u64 + 45568, 8);
									v393 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v8, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v8, 8);
									v396 = cne_r(v351, splat(0u32 as u32));
									v399 = and_r(v396, splat(if ((v328 != 4294967295u32)) { u32::MAX } else { 0 }));
									v400 = any(&v399);
									if v400 {
										v522 = (cx.fp as u64 + 36368);
										v523 = (((v522 as u64)) as *const u32).read_unaligned();
										v524 = (((v178 as u64)) as *const u32).read_unaligned();
										v525 = v328.wrapping_add(v333);
										v526 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v527 = add_r(splat(v525 as u32), v526);
										v528 = fla(cx.fp as u64 + 42496, 176);
										cpy(at((cx.fp as u64 + 42496), iota(0), 176), [(v172 as u64); 16], &v399, 176);
										if ((v524 != 0u32)) {
											v541 = i51aa05125d2556c1(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v399, v528, v177, v334, splat64(v168 as u64), v523, v524.wrapping_sub(1u32), splat64(v171 as u64), v527);
											break 'b116;
										} else {
											v543 = ic71dd3aaf523c7b1(Cx { fp: cx.fp.wrapping_add(50688), ..cx }, v399, v528, v177, v334, splat64(v168 as u64), v523, splat64(v171 as u64), v527);
											break 'b116;
										}
									} else {
										break 'b116;
									}
								}
								v533 = fla(cx.fp as u64 + 41220, 8);
								v534 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v535 = (((cx.fp as u64 + 41220).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
								v536 = v333.wrapping_add(v535);
								v537 = v332.wrapping_add(v87);
								if ((v537 < v329)) {
									(v332, v333) = (v537, v536);
									continue 'l70;
								} else {
									(v547, v548, v549) = (v8, 0u32, v536);
									break 'b71;
								}
							}
						} else {
							(v547, v548, v549) = (v8, 0u32, 0u32);
							break 'b71;
						}
					}
					'l71: loop {
						v550 = any(&v547);
						if v550 {
							v553 = splat(if ((v548 < v192)) { u32::MAX } else { 0 });
							v554 = and_r(v547, v553);
							v555 = any(&v554);
							if v555 {
								'b92: {
									v558 = add_r(splat(v548 as u32), v86);
									v560 = clt_r(v558, splat(v192 as u32));
									v561 = and_r(v554, v560);
									v562 = bic_r(v554, v560);
									v563 = any(&v561);
									if v563 {
										v566 = (cx.fp as u64 + 36368);
										v567 = (((v566 as u64)) as *const u32).read_unaligned();
										v568 = (cx.fp as u64 + 36372);
										v569 = (((v568 as u64)) as *const u32).read_unaligned();
										v570 = ic94564598a0c26bc(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v561, splat64(v172 as u64), v177, splat64(v168 as u64), v558, v567, v569, splat64(0u64 as u64), splat(0u32 as u32));
										v573 = v570;
										break 'b92;
									} else {
										v573 = splat(v48 as u32);
										break 'b92;
									}
								}
								'b113: {
									v574 = bsl_r(v562, splat(0u32 as u32), v573);
									v575 = fla(cx.fp as u64 + 41216, 8);
									v576 = and_r(v86, splat(15));
									v577 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
									v578 = v87.checked_div(16u32).unwrap_or(0);
									if ((v578 <= 1u32)) {
										'b110: {
											v581 = fla(cx.fp as u64 + 44544, 4);
											{ let i = words1(iota(0)); stj_u32(v554, splat(0u32 as u32), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v555 {
												(v585, v586) = (v574, 1u32);
												'l109: loop {
													v587 = { let v = words1(v585); let l = words1(splat(v586 as u32)); let b = bits(&v554); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v588 = iota(cx.lid0 % 32);
													v590 = cge_r(v588, splat(v586 as u32));
													v591 = bic_r(v554, v590);
													v592 = bsl_r(v591, v585, v587);
													v594 = cge_r(v576, splat(v586 as u32));
													v595 = and_r(v554, v594);
													v597 = bsl_r(v595, add_r(v585, v592), v585);
													if v555 {
														v614 = v586.wrapping_shl(1u32 as u32);
														if v555 {
															if ((v614 < 16u32)) {
																(v585, v586) = (v597, v614);
																continue 'l109;
															} else {
																v599 = v597;
																break 'b110;
															}
														} else {
															v599 = v597;
															break 'b110;
														}
													} else {
														v599 = v597;
														break 'b110;
													}
												}
											} else {
												v599 = v574;
												break 'b110;
											}
										}
										v600 = { let v = words1(v599); let l = words1(splat(15u32 as u32)); let b = bits(&v554); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let i = words1(iota(0)); stj_u32(v554, v600, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v602 = fla(cx.fp as u64 + 44288, 8);
										{ let i = words1(iota(0)); stj_u32(v554, sub_r(v599, v574), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v605 = fla(cx.fp as u64 + 44292, 8);
										v606 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
										v607 = (((cx.fp as u64 + 44544).wrapping_add(first(&v554) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v554, splat(v607 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v609 = fla(cx.fp as u64 + 45568, 8);
										cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v554, 8);
										break 'b113;
									} else {
										if v555 {
											'b122: {
												v633 = fla(cx.fp as u64 + 44544, 4);
												if v555 {
													(v636, v637) = (v574, 1u32);
													'l121: loop {
														v638 = { let v = words1(v636); let l = words1(splat(v637 as u32)); let b = bits(&v554); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v639 = iota(cx.lid0 % 32);
														v641 = cge_r(v639, splat(v637 as u32));
														v642 = bic_r(v554, v641);
														v643 = bsl_r(v642, v636, v638);
														v645 = cge_r(v576, splat(v637 as u32));
														v646 = and_r(v554, v645);
														v648 = bsl_r(v646, add_r(v636, v643), v636);
														if v555 {
															v659 = v637.wrapping_shl(1u32 as u32);
															if v555 {
																if ((v659 < 16u32)) {
																	(v636, v637) = (v648, v659);
																	continue 'l121;
																} else {
																	v650 = v648;
																	break 'b122;
																}
															} else {
																v650 = v648;
																break 'b122;
															}
														} else {
															v650 = v648;
															break 'b122;
														}
													}
												} else {
													v650 = v574;
													break 'b122;
												}
											}
											'b146: {
												{ let i = words1(iota(0)); stj_u32(v554, v650, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v653 = ceq_r(v576, splat(15u32 as u32));
												v654 = and_r(v554, v653);
												v655 = any(&v654);
												if v655 {
													v669 = add64(splat64(v41 as u64), mul64(cat_w(v577, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v670 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(v577); stj_u32(v654, v670, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b146;
												} else {
													break 'b146;
												}
											}
											'b173: {
												if ((v578 <= 16u32)) {
													'b165: {
														v678 = clt_r(v576, splat(v578 as u32));
														v679 = and_r(v554, v678);
														v680 = bic_r(v554, v678);
														v684 = ld_u32(base_on(&v679, 0u64.wrapping_add((v41 as u64))), ix_on(v679, v576), 4);
														v685 = bsl_r(v680, splat(0u32 as u32), v684);
														if v555 {
															(v695, v696) = (v685, 1u32);
															'l164: loop {
																v697 = { let v = words1(v695); let l = words1(splat(v696 as u32)); let b = bits(&v554); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v698 = iota(cx.lid0 % 32);
																v700 = cge_r(v698, splat(v696 as u32));
																v701 = bic_r(v554, v700);
																v702 = bsl_r(v701, v695, v697);
																v704 = cge_r(v576, splat(v696 as u32));
																v705 = and_r(v554, v704);
																v707 = bsl_r(v705, add_r(v695, v702), v695);
																if v555 {
																	v724 = v696.wrapping_shl(1u32 as u32);
																	if v555 {
																		if ((v724 < 16u32)) {
																			(v695, v696) = (v707, v724);
																			continue 'l164;
																		} else {
																			v709 = v707;
																			break 'b165;
																		}
																	} else {
																		v709 = v707;
																		break 'b165;
																	}
																} else {
																	v709 = v707;
																	break 'b165;
																}
															}
														} else {
															v709 = v685;
															break 'b165;
														}
													}
													v710 = fla(cx.fp as u64 + 44288, 8);
													v711 = sub_r(v709, v685);
													v713 = { let v = words1(v711); let l = words1(and_r(v577, splat(15u32 as u32))); let b = bits(&v554); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v714 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v554, sub_r(add_r(v713, v714), v574), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v718 = fla(cx.fp as u64 + 44292, 8);
													v719 = { let v = words1(v709); let l = words1(splat(15u32 as u32)); let b = bits(&v554); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let i = words1(iota(0)); stj_u32(v554, v719, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b173;
												} else {
													'b168: {
														v687 = and_r(v554, v116);
														v688 = any(&v687);
														if v688 {
															'b176: {
																if v688 {
																	if ((0u32 < v578)) {
																		(v751, v752) = (0u32, 0u32);
																		'l181: loop {
																			v755 = v41.wrapping_add((((v751 as u64)).wrapping_mul(4u64)));
																			v756 = (((v755 as u64)) as *const u32).read_unaligned();
																			(((v755 as u64)) as *mut u32).write_unaligned(v752);
																			v758 = v752.wrapping_add(v756);
																			if v688 {
																				v771 = v751.wrapping_add(1u32);
																				if v688 {
																					if ((v771 < v578)) {
																						(v751, v752) = (v771, v758);
																						continue 'l181;
																					} else {
																						v760 = v758;
																						break 'b176;
																					}
																				} else {
																					v760 = v758;
																					break 'b176;
																				}
																			} else {
																				v760 = v758;
																				break 'b176;
																			}
																		}
																	} else {
																		v760 = 0u32;
																		break 'b176;
																	}
																} else {
																	v760 = 0u32;
																	break 'b176;
																}
															}
															(((v41.wrapping_add((((v578 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v760);
															break 'b168;
														} else {
															break 'b168;
														}
													}
													v735 = fla(cx.fp as u64 + 44288, 8);
													v739 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v554, v577), 4);
													v740 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v554, sub_r(add_r(v739, v740), v574), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v744 = fla(cx.fp as u64 + 44292, 8);
													v748 = (((v41.wrapping_add((((v578 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v554, splat(v748 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b173;
												}
											}
											v691 = fla(cx.fp as u64 + 44288, 8);
											v692 = fla(cx.fp as u64 + 45568, 8);
											cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v554, 8);
											break 'b113;
										} else {
											break 'b113;
										}
									}
								}
								'b136: {
									v622 = fla(cx.fp as u64 + 45568, 8);
									v623 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v554, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v554, 8);
									v626 = cne_r(v574, splat(0u32 as u32));
									v629 = and_r(v626, splat(if ((v328 != 4294967295u32)) { u32::MAX } else { 0 }));
									v630 = and_r(v554, v629);
									v631 = any(&v630);
									if v631 {
										v779 = (cx.fp as u64 + 36368);
										v780 = (((v779 as u64)) as *const u32).read_unaligned();
										v781 = (cx.fp as u64 + 36372);
										v782 = (((v781 as u64)) as *const u32).read_unaligned();
										v783 = v328.wrapping_add(v549);
										v784 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v786 = ic94564598a0c26bc(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v630, splat64(v172 as u64), v177, splat64(v168 as u64), v558, v780, v782, splat64(v171 as u64), add_r(splat(v783 as u32), v784));
										break 'b136;
									} else {
										break 'b136;
									}
								}
								v789 = fla(cx.fp as u64 + 41220, 8);
								v790 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v791 = (((cx.fp as u64 + 41220).wrapping_add(first(&v554) as u64 * 8)) as *const u32).read_unaligned();
								v793 = if any(&v554) { v549.wrapping_add(v791) } else { v549 };
								if v555 {
									v796 = if any(&v554) { v548.wrapping_add(v87) } else { v548 };
									(v547, v548, v549) = (v554, v796, v793);
									continue 'l71;
								} else {
									return;
								}
							} else {
								return;
							}
						} else {
							return;
						}
					}
				}
			}
		}
	}
}

/// `wv_match_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i876fde07ddd402fe(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v77: R<1>;
	let mut v83: bool;
	let mut v78: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v1)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i6c780865d17456ef(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
			v33 = lo::<1, 2>(v32);
			v35 = lo::<1, 2>(shr64(v32, (32u64 as u32) % 64));
			v37 = ceq_r(v35, splat(1u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v47 = ceq_r(v35, splat(3u32 as u32));
					v48 = and_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v54 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v48);
						v55 = bsl_r(v48, v54, splat(1u32 as u32));
						v56 = orr_r(v38, v48);
						(v59, v60) = (v56, v55);
						break 'b8;
					} else {
						(v59, v60) = (v38, splat(1u32 as u32));
						break 'b8;
					}
				}
				v61 = bic_r(v39, v59);
				v62 = any(&v61);
				if v62 {
					'b14: {
						v65 = ceq_r(v35, splat(2u32 as u32));
						v66 = and_r(v61, v65);
						v67 = any(&v66);
						if v67 {
							v70 = add64(a1, splat64(8u64 as u64));
							v71 = lda_u64(v70, v66);
							v72 = add64(a1, splat64(32u64 as u64));
							v73 = lda_u64(v70, v66);
							v74 = i96434056b4bffcba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v66, v71, v72, v73, v33);
							(v80, v81, v82) = (v66, v74, splat(0u32 as u32));
							'l13: loop {
								v83 = any(&v80);
								if v83 {
									v86 = cne_r(v81, splat(4294967295u32 as u32));
									v87 = and_r(v80, v86);
									v88 = any(&v87);
									if v88 {
										v92 = bsl_r(v87, add_r(v82, splat(1u32 as u32)), v82);
										v93 = bic_r(v87, v59);
										v94 = any(&v93);
										if v94 {
											v97 = i884890b6f5066a4d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a1, v33, v81);
											v98 = bsl_r(v93, v97, v81);
											(v80, v81, v82) = (v93, v98, v92);
											continue 'l13;
										} else {
											v77 = v92;
											break 'b14;
										}
									} else {
										v77 = v82;
										break 'b14;
									}
								} else {
									v77 = v82;
									break 'b14;
								}
							}
						} else {
							v77 = splat(0u32 as u32);
							break 'b14;
						}
					}
					v78 = bsl_r(v61, v77, v60);
					v44 = v78;
					break 'b5;
				} else {
					v44 = v60;
					break 'b5;
				}
			} else {
				v44 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v42 = if529a33cd7e70db4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, v25, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878fdf0ef71f8178(cx: Cx) {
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
	i7213dd19d437e075(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_fits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87b0bda667d341ab(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v21 = (l64(a0)[first(&v2)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = (l64(a1)[first(&v2)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a3)[first(&v2)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v41 = and_r(v40, splat(255u32 as u32));
			v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v46 = i1ba2fa258318c06e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v41, a6);
			v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
			v49 = and_r(v2, v48);
			v50 = bic_r(v2, v49);
			v51 = any(&v50);
			if v51 {
				(v59, v60, v61, v62) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l6: loop {
					'b11: {
						v63 = any(&v59);
						if v63 {
							v71 = clt_r(v60, v45);
							v72 = and_r(v59, v71);
							v73 = any(&v72);
							if v73 {
								'b14: {
									v79 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v60))));
									v81 = add64(a0, cat_w(v79, R([vdupq_n_u32(0); 1])));
									v82 = lda_u32(v81, v72);
									v84 = ceq_r(v82, splat(3u32 as u32));
									v85 = and_r(v72, v84);
									v86 = any(&v85);
									if v86 {
										v89 = i5a831e0cc0a1428e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, v60);
										v93 = lda_u32(add64(a0, cat_w(add_r(v79, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v85);
										v96 = i5a831e0cc0a1428e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v85, a0, a1, a2, v41, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v98 = ne64(v89, v96);
										v99 = and_r(v85, v98);
										v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v61);
										v101 = orr_r(v62, v99);
										v102 = bic_r(v85, v101);
										(v105, v106, v107) = (v102, v101, v100);
										break 'b14;
									} else {
										(v105, v106, v107) = (v10, v62, v61);
										break 'b14;
									}
								}
								'b19: {
									v108 = bic_r(v72, v105);
									v109 = bic_r(v108, v106);
									v110 = any(&v109);
									if v110 {
										'b20: {
											v112 = lda_u32(v81, v109);
											v113 = ceq_r(v112, splat(2u32 as u32));
											v115 = orr_r(v113, ceq_r(v112, splat(4u32 as u32)));
											v117 = orr_r(v115, ceq_r(v112, splat(5u32 as u32)));
											v118 = v117;
											v119 = and_r(v109, v118);
											v120 = any(&v119);
											if v120 {
												v128 = i5a831e0cc0a1428e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, v41, a6, v60);
												v129 = i582c36c88afd5909(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, a3, a4, v79);
												v131 = bsl_r(v119, ne64(v128, v129), v117);
												v134 = v131;
												break 'b20;
											} else {
												v134 = v117;
												break 'b20;
											}
										}
										v135 = v134;
										v136 = and_r(v109, v135);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v107);
										v138 = orr_r(v106, v136);
										(v123, v124) = (v138, v137);
										break 'b19;
									} else {
										(v123, v124) = (v106, v107);
										break 'b19;
									}
								}
								v125 = bic_r(v72, v123);
								v126 = any(&v125);
								if v126 {
									v141 = bsl_r(v125, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62) = (v125, v141, v124, v123);
									continue 'l6;
								} else {
									(v65, v66) = (v123, v124);
									break 'b11;
								}
							} else {
								(v65, v66) = (v62, v61);
								break 'b11;
							}
						} else {
							(v65, v66) = (v62, v61);
							break 'b11;
						}
					}
					v67 = bic_r(v50, v65);
					v68 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
					v55 = v68;
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = i4c3daca5e899678c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, v30, a4, a5, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `wave_seed_seed_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87bbf40886cbadc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v61, v114);
							if v116 {
								v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
								v146 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v115, 176);
								v149 = (((v142.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v150 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v149 as u32));
								v152 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v153 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v152 as u32));
								v155 = (((v142.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v156 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v155 as u32));
								v158 = (((v142.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v159 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v146, splat(v158 as u32));
								v161 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v162 = (l64(v150)[first(&v115)] as u64);
								v163 = (l64(v153)[first(&v115)] as u64);
								v164 = (l64(v156)[first(&v115)] as u64);
								v165 = (l64(v159)[first(&v115)] as u64);
								v166 = i7270e103039ec035(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v162, v163, v164, v165, v161);
								v169 = v166;
								break 'b25;
							} else {
								v169 = v44;
								break 'b25;
							}
						}
						v171 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v169 as u32)))[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v171);
						if v62 {
							v174 = v85.wrapping_add(1u32);
							if v62 {
								if ((v174 < v47)) {
									v85 = v174;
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

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87ce6192ca3d67fa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = ica378a7e573db063(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 6400, 80);
			ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla(cx.fp as u64 + 18432, 80);
			cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v8, 80);
			v15 = i23cfc1d559ddeb47(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i881b808af586ee71(cx: Cx) {
	let mut v10: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<1>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<1>;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<1>;
	let mut v188: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<2>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v205: u32;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v222: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v223: R<2>;
	let mut v225: u32;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v230: u64;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v260: bool;
	let mut v249: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v262: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: u64;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v311: u32;
	let mut v318: u32;
	let mut v313: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v331: bool;
	let mut v308: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v333: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v334: u32;
	let mut v352: R<1>;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 1]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v57 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v92 = iota(cx.lid0);
	v93 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v94 = (cx.fp as u64 + 16896);
	v95 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v97 = (cx.fp as u64 + 59392);
	{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v16, v14, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v16, v14, v100);
			v108 = v12.wrapping_add((((v100.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v111 = v13.wrapping_add(((v100.wrapping_mul(v59) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = v15.wrapping_add(v117);
			v119 = v16.wrapping_add(v117);
			v120 = v91.wrapping_sub(v104);
			v121 = ceq_r(v92, splat(0u32 as u32));
			v122 = v121;
			v123 = any(&v122);
			if v123 {
				'b17: {
					v125 = v43.wrapping_add(0u64);
					v130 = (((v118.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = (v120 >= v130);
					if v131 {
						v145 = splat(if v131 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v142 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v143 = (v142 != 0u32);
							if v143 {
								v154 = splat(if v143 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v150 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v122, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
								v154 = v152;
								break 'b24;
							}
						}
						v156 = (words1(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words1(v145)[first(&v122)] != 0);
					if v146 {
						v162 = 1u32;
						break 'b27;
					} else {
						v162 = 0u32;
						break 'b27;
					}
				}
				(((v125 as u64)) as *mut u32).write_unaligned(v162);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v136 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v137 = (v136 != 0u32);
		if v137 {
			return;
		} else {
			v167 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v167);
			v169 = (cx.fp as u64 + 42496);
			{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v169 as u64) as *mut u8, 176); }
			v171 = (((v111 as u64)) as *const u64).read_unaligned();
			v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v10, v169, ((v171 as u32)));
			v175 = (((v108.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v175);
			v178 = (((v173.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v184 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v119, 2u32, ((420u32.wrapping_add(4u32.wrapping_mul((((v178 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v184)) {
				return;
			} else {
				'b30: {
					v188 = (v120 == 0u32);
					if v188 {
						v192 = v121;
						break 'b30;
					} else {
						v192 = splat(if v188 { u32::MAX } else { 0 });
						break 'b30;
					}
				}
				'b35: {
					v193 = v192;
					v194 = any(&v193);
					if v194 {
						v196 = fla(cx.fp as u64 + 30208, 16);
						v198 = (((v108.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v94, v198);
						v200 = fla(cx.fp as u64 + 42752, 16);
						zro(at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						{ let i = words1(iota(0)); stj_u64(v193, splat64(v199 as u64), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v203 = fla(cx.fp as u64 + 42760, 16);
						v205 = (((v199.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v193, splat(v205 as u32), |j| (((cx.fp as u64 + 42760)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v207 = fla(cx.fp as u64 + 43520, 16);
						cpy(at((cx.fp as u64 + 43520), iota(0), 16), at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						v209 = fla(cx.fp as u64 + 30720, 16);
						cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 43520), iota(0), 16), &v193, 16);
						cpy(at((cx.fp as u64 + 30208), iota(0), 16), at((cx.fp as u64 + 30720), iota(0), 16), &v193, 16);
						if v194 {
							v222 = 0u32;
							'l36: loop {
								v223 = fla(cx.fp as u64 + 31488, 24);
								v225 = (((v176.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v227 = v225.wrapping_sub(6u32).wrapping_add(v222);
								v228 = fla(cx.fp as u64 + 32256, 24);
								i1d2663e648eaa1c0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v176, v227);
								v230 = (cx.fp as u64 + 45056);
								cpy(at((cx.fp as u64 + 32256), iota(0), 24), [(v230 as u64); 16], &v193, 24);
								cpy(at((cx.fp as u64 + 31488), iota(0), 24), at((cx.fp as u64 + 32256), iota(0), 24), &v193, 24);
								v233 = i14f4ed4cb11a3809(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v223);
								v234 = i9936b924d78bad13(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v196, v223, v233);
								v240 = v168.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v222.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0))) as u64)));
								v242 = ceq_r(v234, splat(4294967295u32 as u32));
								v243 = bic_r(v193, v242);
								(((v240 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v243, v234, splat(0u32 as u32)))[last(&v193)] as u32));
								if v194 {
									v249 = v222.wrapping_add(1u32);
									if v194 {
										if ((v249 < 6u32)) {
											v222 = v249;
											continue 'l36;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				v214 = fla(cx.fp as u64 + 30208, 168);
				v215 = fla(cx.fp as u64 + 35584, 168);
				i712642a72949ab41(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v173, v176, v120);
				v217 = fla(cx.fp as u64 + 54272, 168);
				cpy(at((cx.fp as u64 + 35584), iota(0), 168), at((cx.fp as u64 + 54272), iota(0), 168), &v10, 168);
				cpy(at((cx.fp as u64 + 30208), iota(0), 168), at((cx.fp as u64 + 35584), iota(0), 168), &v10, 168);
				v220 = ibd84c6eacd6b073d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v94, v173, v120);
				(v257, v258, v259) = (v10, v92, splat(0u32 as u32));
				'l37: loop {
					'b46: {
						v260 = any(&v257);
						if v260 {
							v269 = clt_r(v258, splat(v220 as u32));
							v270 = and_r(v257, v269);
							v271 = any(&v270);
							if v271 {
								'b53: {
									v274 = cne_r(v258, splat(0u32 as u32));
									v275 = v274;
									v276 = and_r(v270, v275);
									v277 = any(&v276);
									if v277 {
										v280 = add64(v214, splat64(8u64 as u64));
										v281 = ld_u64(((cx.fp as u64 + 30208).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v282 = (((cx.fp as u64 + 30208).wrapping_add(8u64).wrapping_add(first(&v276) as u64 * 168)) as *const u64).read_unaligned();
										v283 = add64(v214, splat64(32u64 as u64));
										v284 = ld_u64(((cx.fp as u64 + 30208).wrapping_add(8u64)) as *const u8, iota(0), 168);
										v285 = (((cx.fp as u64 + 30208).wrapping_add(8u64).wrapping_add(first(&v276) as u64 * 168)) as *const u64).read_unaligned();
										v286 = i158229ebc2baf51a(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v276, splat64(v282 as u64), v283, splat64(v285 as u64), v258);
										v288 = bsl_r(v276, ceq_r(v286, splat(0u32 as u32)), v274);
										v291 = v288;
										break 'b53;
									} else {
										v291 = v274;
										break 'b53;
									}
								}
								'b62: {
									v292 = v291;
									v293 = and_r(v270, v292);
									v294 = any(&v293);
									if v294 {
										v296 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v293, v214, v258);
										v297 = bsl_r(v293, v296, v291);
										v300 = v297;
										break 'b62;
									} else {
										v300 = v291;
										break 'b62;
									}
								}
								v301 = v300;
								v302 = bic_r(v270, v301);
								v305 = bsl_r(v270, add_r(v259, bsl_r(v302, splat(0u32 as u32), splat(1u32 as u32))), v259);
								if v271 {
									v308 = bsl_r(v270, add_r(v258, splat(v93 as u32)), v258);
									(v257, v258, v259) = (v270, v308, v305);
									continue 'l37;
								} else {
									v262 = v305;
									break 'b46;
								}
							} else {
								v262 = v259;
								break 'b46;
							}
						} else {
							v262 = v259;
							break 'b46;
						}
					}
					'b54: {
						v263 = and_r(v92, splat(15));
						v264 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-4))));
						v265 = v93.checked_div(16u32).unwrap_or(0);
						if ((v265 <= 1u32)) {
							v311 = { let v = words1(v262); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v318 = v311;
							break 'b54;
						} else {
							'b61: {
								v313 = { let v = words1(v262); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v315 = ceq_r(v263, splat(0u32 as u32));
								v316 = any(&v315);
								if v316 {
									{ let i = words1(v264); stj_u32(v315, splat(v313 as u32), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b61;
								} else {
									break 'b61;
								}
							}
							(v328, v329, v330) = (v10, v263, splat(0u32 as u32));
							'l63: loop {
								'b70: {
									v331 = any(&v328);
									if v331 {
										v338 = clt_r(v329, splat(v265 as u32));
										v339 = and_r(v328, v338);
										v340 = any(&v339);
										if v340 {
											v346 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v339, v329), 4);
											v348 = bsl_r(v339, add_r(v330, v346), v330);
											if v340 {
												v352 = bsl_r(v339, add_r(v329, splat(16u32 as u32)), v329);
												(v328, v329, v330) = (v339, v352, v348);
												continue 'l63;
											} else {
												v333 = v348;
												break 'b70;
											}
										} else {
											v333 = v330;
											break 'b70;
										}
									} else {
										v333 = v330;
										break 'b70;
									}
								}
								v334 = { let v = words1(v333); let b = bits(&v10); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v318 = v334;
								break 'b54;
							}
						}
					}
					if v123 {
						(((v168.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v120)) as u64))) as u64)) as *mut u32).write_unaligned(v318);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `ord_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88347efa056ab1c4(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v66: R<1>;
	let mut v71: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v100: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v75: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = a4.wrapping_mul(16u32);
			v19 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v17 as u32));
			v21 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
			v23 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
			v26 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v23), 1);
			v28 = add_r(v19, sub_r(a5, v21));
			v31 = clt_r(sub_r(splat(a3 as u32), v19), splat(v17 as u32));
			v32 = bic_r(v0, v31);
			v34 = bsl_r(v32, add_r(v19, splat(v17 as u32)), splat(a3 as u32));
			(v40, v41, v42) = (v0, v19, v28);
			'l3: loop {
				v43 = any(&v40);
				if v43 {
					v46 = clt_r(v41, v34);
					v47 = and_r(v40, v46);
					v48 = any(&v47);
					if v48 {
						'b12: {
							v52 = ceq_r(v41, v21);
							v53 = and_r(v47, v52);
							v54 = bic_r(v47, v53);
							v55 = any(&v54);
							if v55 {
								v60 = clt_r(sub_r(v34, v41), splat(a4 as u32));
								v61 = bic_r(v54, v60);
								v63 = bsl_r(v61, add_r(v41, splat(a4 as u32)), v34);
								(v68, v69, v70) = (v54, v41, v63);
								'l11: loop {
									'b19: {
										v71 = any(&v68);
										if v71 {
											v78 = clt_r(v69, v70);
											v79 = and_r(v68, v78);
											v80 = any(&v79);
											if v80 {
												v84 = R(core::array::from_fn(|r| vshlq_u32(add_r(v69, v70).0[r], vdupq_n_s32(-1))));
												v86 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v84));
												v89 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v79, v86), 1);
												v90 = ic7b81dbbc27c1684(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v79, a0, v89, v26);
												v91 = v90;
												v92 = and_r(v79, v91);
												v93 = bic_r(v79, v91);
												v95 = bsl_r(v92, add_r(v84, splat(1u32 as u32)), v69);
												v96 = bsl_r(v93, v84, v70);
												(v68, v69, v70) = (v79, v95, v96);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v75 = bsl_r(v54, add_r(v42, sub_r(v69, v41)), v42);
									v66 = v75;
									break 'b12;
								}
							} else {
								v66 = v42;
								break 'b12;
							}
						}
						if v48 {
							v100 = bsl_r(v47, add_r(v41, splat(a4 as u32)), v41);
							(v40, v41, v42) = (v47, v100, v66);
							continue 'l3;
						} else {
							v38 = v66;
							break 'b4;
						}
					} else {
						v38 = v42;
						break 'b4;
					}
				} else {
					v38 = v42;
					break 'b4;
				}
			}
		} else {
			v36 = i8ac8b2cdc69ce8e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, a3, a4, a5);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i884890b6f5066a4d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(32u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i1a08ab37dd7c99e8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i1a08ab37dd7c99e8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = id085b63625d54964(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i886369fa5442218f(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v55: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: u8;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v65: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: bool;
	let mut v82: bool;
	let mut v85: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v55 = true;
						break 'b8;
					} else {
						v55 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v55 {
						(v36, v37, v38, v39) = (v9, 0u32, v17, v13);
						'l11: loop {
							'b17: {
								v40 = v18.wrapping_add(64u64);
								v43 = v40.wrapping_add(((v37.wrapping_mul(16u32) as u64)));
								v45 = (((base_on(&v36, (v43.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 > 0u32)) {
									v60 = (((base_on(&v36, (v43.wrapping_add(8u64) as u64)) as u64)) as *const u8).read_unaligned();
									if ((((v60 as u32)) == a1)) {
										v65 = if any(&v36) { true } else { v38 };
										v66 = orr_r(v39, v36);
										(v69, v70) = (v66, v65);
										break 'b17;
									} else {
										(v69, v70) = (v39, v38);
										break 'b17;
									}
								} else {
									(v69, v70) = (v39, v38);
									break 'b17;
								}
							}
							v71 = bic_r(v36, v69);
							v72 = any(&v71);
							if v72 {
								v75 = if any(&v71) { v37.wrapping_add(1u32) } else { v37 };
								if v72 {
									'b24: {
										v78 = (v75 < v33);
										if v78 {
											v82 = if any(&v71) { ((v75 < 4u32)) } else { v78 };
											v85 = v82;
											break 'b24;
										} else {
											v85 = v78;
											break 'b24;
										}
									}
									if v85 {
										(v36, v37, v38, v39) = (v71, v75, v70, v69);
										continue 'l11;
									} else {
										(v48, v49) = (v69, v70);
										break 'b12;
									}
								} else {
									(v48, v49) = (v69, v70);
									break 'b12;
								}
							} else {
								(v48, v49) = (v69, v70);
								break 'b12;
							}
						}
					} else {
						(v48, v49) = (v13, v17);
						break 'b12;
					}
				}
				v50 = bic_r(v9, v48);
				v51 = if any(&v50) { false } else { v49 };
				v29 = v51;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88fca1efdff4fedb(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v52: R<2>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i17f594a1b0a79e33(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

