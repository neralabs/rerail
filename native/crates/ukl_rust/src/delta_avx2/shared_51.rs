//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab21a058797b8c55(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i64) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(18176), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
	v9 = fla((cx.fp as u64).wrapping_add(59904), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v12 = fla((cx.fp as u64).wrapping_add(6704), 368);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(6680), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6664), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(30208), 368);
	cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(6400), &v0, 368);
	return ;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab47632e306756c2(cx: Cx) {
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
	ied28829cd1f723fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_label_grow`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5c91819b6ad9dd(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: u32;
	let mut v93: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v94: u64;
	let mut v97: u64;
	let mut v102: bool;
	let mut v77: u32;
	let mut v85: u32;
	let mut v108: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: i64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v148: u64;
	let mut v156: bool;
	let mut v153: bool;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v173: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						'b14: {
							v38 = any(&v4);
							if v38 {
								v48 = 0u32;
								'l13: loop {
									v49 = a0.wrapping_add(18768u64);
									v52 = v49.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
									v56 = (((v52.wrapping_add((((v48 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v57 = (v56 as u64);
									v58 = a0.wrapping_add(51536u64);
									v59 = 4u32.wrapping_mul(v37);
									v61 = v59.wrapping_add(2u32.wrapping_mul(v48));
									v64 = v58.wrapping_add((((v61 as u64)).wrapping_mul(4u64)));
									(((v64 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
									v70 = v58.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v70 as u64)) as *mut u32).write_unaligned(((v57.wrapping_shr(32u64 as u32) as u32)));
									if v38 {
										v77 = v48.wrapping_add(1u32);
										if v38 {
											if ((v77 < 2u32)) {
												v48 = v77;
												continue 'l13;
											} else {
												break 'b14;
											}
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								}
							} else {
								break 'b14;
							}
						}
						if v38 {
							v85 = v37.wrapping_add(1u32);
							if v38 {
								if ((v85 < v23)) {
									v37 = v85;
									continue 'l7;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						} else {
							break 'b8;
						}
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v40 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v40 as u64)));
				if ((0u32 < v40)) {
					v93 = 0u32;
					'l15: loop {
						v94 = a0.wrapping_add(18768u64);
						v97 = v94.wrapping_add((((v93 as u64)).wrapping_mul(16u64)));
						(((v97.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v97.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v102 = any(&v4);
						if v102 {
							v108 = v93.wrapping_add(1u32);
							if v102 {
								if ((v108 < v40)) {
									v93 = v108;
									continue 'l15;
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
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v116 = 0u32;
				'l31: loop {
					'b40: {
						v117 = a0.wrapping_add(51536u64);
						v118 = 4u32.wrapping_mul(v116);
						v122 = (((v117.wrapping_add((((v118 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v123 = (v122 as u64);
						v128 = (((v117.wrapping_add((((v118.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v132 = (((v123 | (((v128 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v137 = (((v117.wrapping_add((((v118.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 as u64);
						v143 = (((v117.wrapping_add((((v118.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v148 = (((((v138 | (((v143 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v132 == (-1i64 as i64))) {
							break 'b40;
						} else {
							v156 = any(&v4);
							if v156 {
								v158 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v132);
								v159 = a0.wrapping_add(18768u64);
								v162 = v159.wrapping_add((((v158 as u64)).wrapping_mul(16u64)));
								(((v162.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v132);
								v165 = v162.wrapping_add(8u64);
								(((v165 as u64)) as *mut i64).write_unaligned(((v148 as i64)));
								v168 = (((v24 as u64)) as *const u64).read_unaligned();
								(((v24 as u64)) as *mut u64).write_unaligned(v168.wrapping_add(1u64));
								break 'b40;
							} else {
								break 'b40;
							}
						}
					}
					v153 = any(&v4);
					if v153 {
						v173 = v116.wrapping_add(1u32);
						if v153 {
							if ((v173 < v23)) {
								v116 = v173;
								continue 'l31;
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

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab87d5bdda5b3807(cx: Cx) {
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
	i538a2efdc02e24c3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab95b5c09ae1f91d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: i64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v98: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v212: R<1>;
	'b3: {
		v3 = k;
		v14 = 0i64;
		v22 = add64(a0, splat64(340u64 as u64));
		v23 = lda_u32(v22, v3);
		v24 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v23); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v25 = lda_u32(v22, v3);
		v27 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
		v28 = lda_u32(v22, v3);
		v30 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v28); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
		v31 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v32 = add64(a0, splat64(248u64 as u64));
		v33 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v34 = (l64(v32)[first(&v3) & 7] as u64);
		v36 = eq64(v32, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			i3a83daf59f78bb2e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v32, v30, v27);
			v41 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			iadd03de7fe7394b8(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v34, v30, v27);
			v45 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v3, 32);
	v49 = mul_r(v24, splat(128u32 as u32));
	v50 = fla((cx.fp as u64).wrapping_add(12564), 32);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
	v52 = add_r(v49, splat(128u32 as u32));
	v54 = clt_r(v51, v52);
	v55 = bic_r(v3, v54);
	v56 = bsl_r(v55, v52, v51);
	v58 = cge_r(v49, v56);
	v59 = and_r(v3, v58);
	v60 = bic_r(v3, v59);
	v61 = any(&v60);
	if v61 {
		'b8: {
			v63 = i4d1f88618ea44484(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, a0, v31, splat(0u32 as u32));
			v64 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v66 = i4d1f88618ea44484(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, a0, v31, sub_r(v64, splat(1u32 as u32)));
			v67 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v68 = iecaa55c08abd065e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, v63, v66, v67);
			v69 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v71 = cgt_r(v49, splat(0u32 as u32));
			v72 = and_r(v60, v71);
			v73 = bic_r(v60, v71);
			v74 = any(&v72);
			if v74 {
				v78 = i4d1f88618ea44484(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v31, sub_r(v49, splat(1u32 as u32)));
				v81 = v78;
				break 'b8;
			} else {
				v81 = splat64(v14 as u64);
				break 'b8;
			}
		}
		v82 = bsl_w(v73, splat64((0i64 as i64) as u64), v81);
		v83 = fla((cx.fp as u64).wrapping_add(16384), 16);
		v84 = (cx.fp as u64).wrapping_add(22016);
		(((v84 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v87 = (cx.fp as u64).wrapping_add(22024);
		(((v87 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v89 = (cx.fp as u64).wrapping_add(22528);
		core::ptr::copy((v84 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		v91 = (cx.fp as u64).wrapping_add(16896);
		core::ptr::copy((v89 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16384), iota(0), 16), [(v91 as u64); 8], &v60, 16);
		v94 = fla((cx.fp as u64).wrapping_add(17408), 16);
		(((v84 as u64)) as *mut u64).write_unaligned(0u64);
		(((v87 as u64)) as *mut i64).write_unaligned(v69);
		core::ptr::copy((v84 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		v98 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v89 as u64) as *const u8, (v98 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 16), [(v98 as u64); 8], &v60, 16);
		(v102, v103, v104, v105, v106, v107) = (v60, v49, splat64((9223372036854775807i64 as i64) as u64), splat64(v69 as u64), v82, splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v108 = any(&v102);
				if v108 {
					v167 = clt_r(v103, v56);
					v168 = and_r(v102, v167);
					v169 = any(&v168);
					if v169 {
						v172 = i4d1f88618ea44484(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, a0, v31, v103);
						v174 = lt64s(v172, v104);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v104, v172), v104);
						v179 = lt64s(v105, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v105, v172), v105);
						v183 = ceq_r(v103, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v106));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v107, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v107);
						v191 = bsl_w(v168, v172, v106);
						v192 = fla((cx.fp as u64).wrapping_add(19200), 16);
						v193 = fla((cx.fp as u64).wrapping_add(19712), 16);
						ibea618a69efb74bd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v172, v63, v103, v68);
						v195 = fla((cx.fp as u64).wrapping_add(26624), 16);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(26624), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(19712), &v168, 16);
						v198 = fla((cx.fp as u64).wrapping_add(20224), 16);
						i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v83, v192);
						v200 = fla((cx.fp as u64).wrapping_add(23552), 16);
						cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23552), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(20224), &v168, 16);
						v203 = fla((cx.fp as u64).wrapping_add(20736), 16);
						i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v94, v192);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(23552), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(20736), &v168, 16);
						v207 = bic_r(v168, v59);
						v208 = any(&v207);
						if v208 {
							v212 = bsl_r(v207, add_r(v103, splat(1u32 as u32)), v103);
							(v102, v103, v104, v105, v106, v107) = (v207, v212, v177, v182, v191, v190);
							continue 'l9;
						} else {
							(v110, v111, v112) = (v177, v182, v190);
							break 'b14;
						}
					} else {
						(v110, v111, v112) = (v104, v105, v107);
						break 'b14;
					}
				} else {
					(v110, v111, v112) = (v104, v105, v107);
					break 'b14;
				}
			}
			v113 = fla((cx.fp as u64).wrapping_add(22016), 104);
			cpy(at((cx.fp as u64).wrapping_add(22016), iota(0), 104), l64(v32), &v60, 104);
			v115 = fla((cx.fp as u64).wrapping_add(22060), 104);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v118 = add_r(mul_r(splat(2u32 as u32), v30), v27);
			v119 = fla((cx.fp as u64).wrapping_add(22108), 104);
			v120 = ld_u32(((cx.fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v124 = add_r(v116, mul_r(add_r(mul_r(v118, v120), v24), splat(64u32 as u32)));
			v125 = lda_u64(v32, v60);
			sta_u64(add64(v125, cat_w(v124, R([vdupq_n_u32(0); 1]))), v60, v110);
			v129 = lda_u64(v32, v60);
			sta_u64(add64(v129, cat_w(add_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v60, v111);
			v134 = lda_u64(v32, v60);
			v137 = add64(v134, cat_w(add_r(v124, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v138 = ld_u64(((cx.fp as u64).wrapping_add(16384)) as *const u8, iota(0), 16);
			sta_u64(v137, v60, v138);
			v140 = lda_u64(v32, v60);
			v143 = add64(v140, cat_w(add_r(v124, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v144 = fla((cx.fp as u64).wrapping_add(16392), 16);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(16392)) as *const u8, iota(0), 16);
			sta_u64(v143, v60, v145);
			v147 = lda_u64(v32, v60);
			v150 = add64(v147, cat_w(add_r(v124, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v151 = ld_u64(((cx.fp as u64).wrapping_add(17408)) as *const u8, iota(0), 16);
			sta_u64(v150, v60, v151);
			v153 = lda_u64(v32, v60);
			v156 = add64(v153, cat_w(add_r(v124, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v157 = fla((cx.fp as u64).wrapping_add(17416), 16);
			v158 = ld_u64(((cx.fp as u64).wrapping_add(17416)) as *const u8, iota(0), 16);
			sta_u64(v156, v60, v158);
			v160 = lda_u64(v32, v60);
			sta_u32(add64(v160, cat_w(add_r(v124, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v60, v112);
			return ;
		}
	} else {
		return ;
	}
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac635ffda0bc4997(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v12: R<1>;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v86: u64;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: bool;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: i64;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v139: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v141: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v142: R<1>;
	let mut v218: u32;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v223: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v175: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v230: bool;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v258: u64;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v274: R<1>;
	let mut v289: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v291: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v354: bool;
	let mut v314: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v356: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v366: u32;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v383: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v392: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v385: R<1>;
	let mut v457: R<2>;
	let mut v459: u64;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v400: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: u64;
	let mut v414: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v482: R<2>;
	let mut v483: i64;
	let mut v484: R<2>;
	let mut v485: u64;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v418: R<1>;
	let mut v422: u32;
	let mut v423: u32;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v510: bool;
	let mut v501: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v512: R<1>;
	let mut v431: R<1>;
	let mut v528: u32;
	let mut v529: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: u32;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v545: bool;
	let mut v554: u32;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v547: R<1>;
	let mut v562: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v569: u64;
	let mut v576: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v580: R<1>;
	let mut v585: R<1>;
	let mut v601: u32;
	let mut v594: R<2>;
	let mut v587: R<2>;
	let mut v588: u32;
	let mut v595: R<2>;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v617: R<1>;
	let mut v589: R<2>;
	let mut v590: i64;
	let mut v592: R<2>;
	let mut v607: u32;
	let mut v610: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				v44 = fla((cx.fp as u64).wrapping_add(768), 80);
				v45 = fla((cx.fp as u64).wrapping_add(3328), 80);
				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
				v47 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v40, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v40, 80);
				v50 = fla((cx.fp as u64).wrapping_add(816), 80);
				v51 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
				v52 = fla((cx.fp as u64).wrapping_add(812), 80);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
				v54 = sub_r(v51, v53);
				v55 = fla((cx.fp as u64).wrapping_add(820), 80);
				v56 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
				v57 = bsl_r(v40, v56, v34);
				v58 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v40) & 7] as *const u8, (v58 as u64) as *mut u8, 80); }
				v61 = ceq_r(v54, splat(0u32 as u32));
				v62 = and_r(v40, v61);
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v67 = fla((cx.fp as u64).wrapping_add(832), 80);
						v68 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v69 = v68;
						v70 = and_r(v63, v69);
						v71 = any(&v70);
						if v71 {
							'b13: {
								v74 = a0.wrapping_add(304u64);
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((v75 != 0u32)) {
									v84 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
									v86 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v94 = lda_u64(add64(v84, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v86.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v70);
									v97 = v94;
									break 'b13;
								} else {
									v97 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v99 = eq64(v97, splat64(0u64 as u64));
							v100 = and_r(v70, v99);
							v102 = bsl_r(v100, add_r(v35, v54), v35);
							v103 = orr_r(v62, v100);
							v104 = bic_r(v70, v103);
							v105 = any(&v104);
							if v105 {
								v107 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v109 = lda_u32(add64(v107, splat64(632u64 as u64)), v104);
								v111 = v97;
								v118 = mul64(shr64(add64(add64(v111, mul64(splat64(4u64 as u64), add64(cat_w(v109, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v119 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v120 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v104, a0, 0u32);
								v133 = lda_u32(add64(v119, add64(v97, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v120 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v109)), R([vdupq_n_u32(0); 1])))), v104);
								(v136, v137, v138) = (v104, v133, v102);
								'l20: loop {
									'b28: {
										v139 = any(&v136);
										if v139 {
											v145 = cne_r(v137, splat(0u32 as u32));
											v146 = and_r(v136, v145);
											v147 = any(&v146);
											if v147 {
												'b35: {
													v150 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v152 = sub_r(add_r(v150, v137), splat(1u32 as u32));
													v153 = (((v74 as u64)) as *const u32).read_unaligned();
													v154 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v146, splat64(a0 as u64), v44, v152, splat(v153 as u32));
													v155 = ceq_r(v154, splat((0i64 as i32) as u32));
													v156 = v155;
													v157 = and_r(v146, v156);
													v158 = any(&v157);
													if v158 {
														v161 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v164 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v157, splat64(a0 as u64), v44, sub_r(add_r(v161, v137), splat(1u32 as u32)));
														v166 = bsl_r(v157, ceq_r(v164, R([vdupq_n_u32(0); 1])), v155);
														v169 = v166;
														break 'b35;
													} else {
														v169 = v155;
														break 'b35;
													}
												}
												v170 = v169;
												v171 = and_r(v146, v170);
												v173 = bsl_r(v171, add_r(v138, splat(1u32 as u32)), v138);
												if v147 {
													v175 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
													v182 = lda_u32(add64(v175, add64(v118, cat_w(mul_r(splat(4u32 as u32), sub_r(v137, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v146);
													v183 = bsl_r(v146, v182, v137);
													(v136, v137, v138) = (v146, v183, v173);
													continue 'l20;
												} else {
													v141 = v173;
													break 'b28;
												}
											} else {
												v141 = v138;
												break 'b28;
											}
										} else {
											v141 = v138;
											break 'b28;
										}
									}
									v142 = orr_r(v103, v104);
									(v79, v80) = (v142, v141);
									break 'b12;
								}
							} else {
								(v79, v80) = (v103, v102);
								break 'b12;
							}
						} else {
							(v79, v80) = (v62, v35);
							break 'b12;
						}
					}
					v81 = bic_r(v63, v79);
					v82 = any(&v81);
					if v82 {
						'b21: {
							v186 = a0.wrapping_add(304u64);
							v187 = (((v186 as u64)) as *const u32).read_unaligned();
							v188 = (v187 != 0u32);
							if v188 {
								v191 = i37c052189a20996d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v81, a0, v34);
								v193 = bsl_r(v81, ceq_r(v191, R([vdupq_n_u32(0); 1])), splat(if v188 { u32::MAX } else { 0 }));
								v196 = v193;
								break 'b21;
							} else {
								v196 = splat(if v188 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v197 = v196;
						v198 = and_r(v81, v197);
						v199 = orr_r(v79, v198);
						v200 = bic_r(v81, v199);
						v201 = any(&v200);
						if v201 {
							v203 = ibb0f333e1aa561c9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v200, splat64(a0 as u64), v44);
							v204 = v203;
							v205 = and_r(v200, v204);
							v206 = a0.wrapping_add(332u64);
							v207 = (((base_on(&v205, (v206 as u64)) as u64)) as *const u32).read_unaligned();
							v208 = a0.wrapping_add(328u64);
							v209 = (((base_on(&v205, (v208 as u64)) as u64)) as *const u32).read_unaligned();
							v212 = bsl_r(v205, add_r(v80, splat(v207.wrapping_sub(v209) as u32)), v80);
							v213 = orr_r(v199, v205);
							v214 = bic_r(v200, v213);
							v215 = any(&v214);
							if v215 {
								v218 = (((v186 as u64)) as *const u32).read_unaligned();
								if ((v218 == 0u32)) {
									v223 = bsl_r(v214, add_r(v212, v54), v212);
									(v33, v34, v35) = (v40, v57, v223);
									continue 'l1;
								} else {
									if v215 {
										(v228, v229) = (v214, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v230 = any(&v228);
												if v230 {
													'b46: {
														v238 = (((v186 as u64)) as *const u32).read_unaligned();
														v239 = clt_r(v229, splat(v238 as u32));
														v240 = v239;
														v241 = and_r(v228, v240);
														v242 = fla((cx.fp as u64).wrapping_add(824), 80);
														v243 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
														v245 = and_r(v239, clt_r(v229, v243));
														v246 = v245;
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															v251 = fla((cx.fp as u64).wrapping_add(792), 80);
															v252 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
															v255 = lda_u8(add64(v252, cat_w(v229, R([vdupq_n_u32(0); 1]))), v247);
															v256 = v255;
															v258 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v265 = bsl_r(v247, ceq_r(v256, and_r((lo::<1, 2>(shrv64(splat64(v258 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v229), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v245);
															v268 = v265;
															break 'b46;
														} else {
															v268 = v245;
															break 'b46;
														}
													}
													v269 = v268;
													v270 = and_r(v228, v269);
													v271 = any(&v270);
													if v271 {
														v274 = bsl_r(v270, add_r(v229, splat(1u32 as u32)), v229);
														(v228, v229) = (v270, v274);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v232 = (((v186 as u64)) as *const u32).read_unaligned();
												v234 = ceq_r(v229, splat(v232 as u32));
												v235 = and_r(v214, v234);
												v236 = any(&v235);
												if v236 {
													v277 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v278 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
													(v286, v287, v288) = (v235, v277, v278);
													'l51: loop {
														'b59: {
															v289 = any(&v286);
															if v289 {
																v294 = clt_r(v287, v288);
																v295 = and_r(v286, v294);
																v296 = any(&v295);
																if v296 {
																	v300 = R(core::array::from_fn(|r| vshlq_u32(add_r(v287, v288).0[r], vdupq_n_s32(-1))));
																	v301 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v295, splat64(a0 as u64), v44, v300, v229);
																	v303 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v304 = and_r(v295, v303);
																	v305 = bic_r(v295, v303);
																	v307 = bsl_r(v304, add_r(v300, splat(1u32 as u32)), v287);
																	v308 = bsl_r(v305, v300, v288);
																	(v286, v287, v288) = (v295, v307, v308);
																	continue 'l51;
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														v291 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v311, v312, v313) = (v235, v287, v291);
														'l61: loop {
															'b71: {
																v314 = any(&v311);
																if v314 {
																	v322 = clt_r(v312, v313);
																	v323 = and_r(v311, v322);
																	v324 = any(&v323);
																	if v324 {
																		v328 = R(core::array::from_fn(|r| vshlq_u32(add_r(v312, v313).0[r], vdupq_n_s32(-1))));
																		v329 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v323, splat64(a0 as u64), v44, v328, v229);
																		v331 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v332 = and_r(v323, v331);
																		v333 = bic_r(v323, v331);
																		v335 = bsl_r(v332, add_r(v328, splat(1u32 as u32)), v312);
																		v336 = bsl_r(v333, v328, v313);
																		(v311, v312, v313) = (v323, v335, v336);
																		continue 'l61;
																	} else {
																		break 'b71;
																	}
																} else {
																	break 'b71;
																}
															}
															v318 = bsl_r(v235, add_r(v212, sub_r(v312, v287)), v212);
															v319 = orr_r(v213, v235);
															(v281, v282) = (v319, v318);
															break 'b52;
														}
													}
												} else {
													(v281, v282) = (v213, v212);
													break 'b52;
												}
											}
											v283 = bic_r(v214, v281);
											v284 = any(&v283);
											if v284 {
												v339 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
												v341 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v342 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v343 = v342;
												v344 = bic_r(v283, v343);
												v345 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v347 = lda_u32(add64(v345, splat64(36u64 as u64)), v344);
												v348 = bsl_r(v344, v347, splat(0u32 as u32));
												(v351, v352, v353) = (v283, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l60: loop {
													'b68: {
														v354 = any(&v351);
														if v354 {
															v358 = clt_r(v352, v348);
															v361 = and_r(v358, ceq_r(v353, splat(4294967295u32 as u32)));
															v362 = and_r(v351, v361);
															v363 = any(&v362);
															if v363 {
																v366 = (words1(v352)[first(&v362) & 7] as u32);
																v367 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v362, v44, v366);
																v369 = lda_u32(add64(v367, splat64(4u64 as u64)), v362);
																v370 = ceq_r(v369, splat(2u32 as u32));
																v371 = v370;
																v372 = and_r(v362, v371);
																v374 = lda_u32(add64(v367, splat64(0u64 as u64)), v372);
																v375 = (((base_on(&v372, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																v377 = and_r(v370, cge_r(v374, splat(v375 as u32)));
																(v380, v381, v382) = (v362, splat(0u32 as u32), v377);
																'l72: loop {
																	'b81: {
																		v383 = any(&v380);
																		if v383 {
																			v392 = (((v186 as u64)) as *const u32).read_unaligned();
																			v395 = and_r(clt_r(v381, splat(v392 as u32)), v382);
																			v396 = and_r(v380, v395);
																			v397 = any(&v396);
																			if v397 {
																				v400 = add64(v367, splat64(8u64 as u64));
																				v404 = lda_u16(add64(v400, cat_w(mul_r(splat(2u32 as u32), v381), R([vdupq_n_u32(0); 1]))), v396);
																				v405 = v404;
																				v407 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v414 = bsl_r(v396, ceq_r(v405, and_r((lo::<1, 2>(shrv64(splat64(v407 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v381), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v382);
																				if v397 {
																					v418 = bsl_r(v396, add_r(v381, splat(1u32 as u32)), v381);
																					(v380, v381, v382) = (v396, v418, v414);
																					continue 'l72;
																				} else {
																					v385 = v414;
																					break 'b81;
																				}
																			} else {
																				v385 = v382;
																				break 'b81;
																			}
																		} else {
																			v385 = v382;
																			break 'b81;
																		}
																	}
																	'b92: {
																		v387 = ceq_r(v385, R([vdupq_n_u32(0); 1]));
																		v388 = and_r(v362, v387);
																		v389 = bic_r(v362, v388);
																		v390 = any(&v389);
																		if v390 {
																			i2c7007aee2417bd6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v389, splat64(a0 as u64), v367);
																			v422 = (((v206 as u64)) as *const u32).read_unaligned();
																			v423 = (((v208 as u64)) as *const u32).read_unaligned();
																			v425 = bsl_r(v389, splat(v422.wrapping_sub(v423) as u32), v353);
																			v428 = v425;
																			break 'b92;
																		} else {
																			v428 = v353;
																			break 'b92;
																		}
																	}
																	if v363 {
																		v431 = bsl_r(v362, add_r(v352, splat(1u32 as u32)), v352);
																		(v351, v352, v353) = (v362, v431, v428);
																		continue 'l60;
																	} else {
																		v356 = v428;
																		break 'b68;
																	}
																}
															} else {
																v356 = v353;
																break 'b68;
															}
														} else {
															v356 = v353;
															break 'b68;
														}
													}
													if v284 {
														'b84: {
															v434 = ceq_r(v356, splat(4294967295u32 as u32));
															v435 = v434;
															v436 = and_r(v283, v435);
															v437 = (((base_on(&v436, (v186 as u64)) as u64)) as *const u32).read_unaligned();
															v439 = and_r(v434, splat(if ((v437 == 1u32)) { u32::MAX } else { 0 }));
															v440 = v439;
															v441 = and_r(v283, v440);
															v442 = fla((cx.fp as u64).wrapping_add(800), 80);
															v443 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
															v445 = and_r(v439, ne64(v443, splat64(0u64 as u64)));
															v446 = v445;
															v447 = and_r(v283, v446);
															v448 = fla((cx.fp as u64).wrapping_add(808), 80);
															v449 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
															v452 = and_r(v445, cne_r(v449, splat(2u32 as u32)));
															v453 = and_r(v283, v452);
															v454 = any(&v453);
															if v454 {
																v457 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v459 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v463 = i5296aa4eb0c132ee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v453, v457, splat(((((v459.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v465 = v463;
																v467 = ne64(v465, splat64(0u64 as u64));
																v468 = and_r(v453, v467);
																v469 = any(&v468);
																if v469 {
																	'b93: {
																		v482 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v483 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, a0, 0u32);
																		v484 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v485 = (l64(v465)[first(&v468) & 7] as u64);
																		v487 = eq64(v465, splat64(v485 as u64));
																		v488 = bic_r(v468, v487);
																		v489 = any(&v488);
																		if v489 {
																			i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v465, splat64(v483 as u64));
																			v493 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		} else {
																			i376bdd880cde7963(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v485, splat64(v483 as u64));
																			v497 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v468, 8);
																	v501 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v502 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v503 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v505 = bsl_r(v468, sub_r(v502, v503), v356);
																	v472 = v505;
																	break 'b84;
																} else {
																	v472 = v356;
																	break 'b84;
																}
															} else {
																v472 = v356;
																break 'b84;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
														v474 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v475 = v474;
														v476 = bic_r(v283, v475);
														v477 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v479 = lda_u32(add64(v477, splat64(36u64 as u64)), v476);
														v480 = bsl_r(v476, v479, splat(0u32 as u32));
														(v507, v508, v509) = (v283, splat(0u32 as u32), v472);
														'l91: loop {
															'b100: {
																v510 = any(&v507);
																if v510 {
																	v520 = clt_r(v508, v480);
																	v523 = and_r(v520, ceq_r(v509, splat(4294967295u32 as u32)));
																	v524 = and_r(v507, v523);
																	v525 = any(&v524);
																	if v525 {
																		v528 = (words1(v508)[first(&v524) & 7] as u32);
																		v529 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v524, v44, v528);
																		v531 = lda_u32(add64(v529, splat64(4u64 as u64)), v524);
																		v532 = ceq_r(v531, splat(0u32 as u32));
																		v533 = v532;
																		v534 = and_r(v524, v533);
																		v536 = lda_u32(add64(v529, splat64(0u64 as u64)), v534);
																		v537 = (((base_on(&v534, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																		v539 = and_r(v532, ceq_r(v536, splat(v537 as u32)));
																		(v542, v543, v544) = (v524, splat(0u32 as u32), v539);
																		'l101: loop {
																			'b106: {
																				v545 = any(&v542);
																				if v545 {
																					v554 = (((v186 as u64)) as *const u32).read_unaligned();
																					v557 = and_r(clt_r(v543, splat(v554 as u32)), v544);
																					v558 = and_r(v542, v557);
																					v559 = any(&v558);
																					if v559 {
																						v562 = add64(v529, splat64(8u64 as u64));
																						v566 = lda_u16(add64(v562, cat_w(mul_r(splat(2u32 as u32), v543), R([vdupq_n_u32(0); 1]))), v558);
																						v567 = v566;
																						v569 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v576 = bsl_r(v558, ceq_r(v567, and_r((lo::<1, 2>(shrv64(splat64(v569 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v543), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v544);
																						if v559 {
																							v580 = bsl_r(v558, add_r(v543, splat(1u32 as u32)), v543);
																							(v542, v543, v544) = (v558, v580, v576);
																							continue 'l101;
																						} else {
																							v547 = v576;
																							break 'b106;
																						}
																					} else {
																						v547 = v544;
																						break 'b106;
																					}
																				} else {
																					v547 = v544;
																					break 'b106;
																				}
																			}
																			'b113: {
																				v549 = ceq_r(v547, R([vdupq_n_u32(0); 1]));
																				v550 = and_r(v524, v549);
																				v551 = bic_r(v524, v550);
																				v552 = any(&v551);
																				if v552 {
																					'b116: {
																						if v552 {
																							v601 = (((v186 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v601)) {
																								(v587, v588) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l119: loop {
																									v589 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																									v590 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, a0, v588);
																									v592 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v589, 0u32, v587, splat64(((v590 as u64)) as u64));
																									if v552 {
																										v607 = v588.wrapping_add(1u32);
																										if v552 {
																											v610 = (((v186 as u64)) as *const u32).read_unaligned();
																											if ((v607 < v610)) {
																												(v587, v588) = (v592, v607);
																												continue 'l119;
																											} else {
																												v594 = v592;
																												break 'b116;
																											}
																										} else {
																											v594 = v592;
																											break 'b116;
																										}
																									} else {
																										v594 = v592;
																										break 'b116;
																									}
																								}
																							} else {
																								v594 = splat64(2611923443488327891u64 as u64);
																								break 'b116;
																							}
																						} else {
																							v594 = splat64(2611923443488327891u64 as u64);
																							break 'b116;
																						}
																					}
																					v595 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																					v596 = (words1(v508)[first(&v551) & 7] as u32);
																					v597 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v595, 0u32, v596, v594);
																					v599 = bsl_r(v551, (lo::<1, 2>(v597)), v509);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v509;
																					break 'b113;
																				}
																			}
																			if v525 {
																				v617 = bsl_r(v524, add_r(v508, splat(1u32 as u32)), v508);
																				(v507, v508, v509) = (v524, v617, v585);
																				continue 'l91;
																			} else {
																				v512 = v585;
																				break 'b100;
																			}
																		}
																	} else {
																		v512 = v509;
																		break 'b100;
																	}
																} else {
																	v512 = v509;
																	break 'b100;
																}
															}
															v514 = ceq_r(v512, splat(4294967295u32 as u32));
															v515 = bic_r(v283, v514);
															v518 = bsl_r(v283, add_r(v282, bsl_r(v515, v512, v54)), v282);
															(v33, v34, v35) = (v40, v57, v518);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v57, v282);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v57, v282);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v57, v212);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v57, v212);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v57, v80);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v57, v80);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v57, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac82cab901217f9f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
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
					v58 = a0.wrapping_add(488u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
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
							v93 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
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
							v134 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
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
								v161 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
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
									v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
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

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacf2a98d995d8097(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v71: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v80: u64;
	let mut v84: u32;
	let mut v85: u64;
	let mut v87: u64;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(512);
	v9 = (!63u32);
	(((v8 as u64)) as *mut u64).write_unaligned(a0.wrapping_add(((((623u32 & v9)) as u64))));
	v14 = (cx.fp as u64).wrapping_add(520);
	(((v14 as u64)) as *mut u32).write_unaligned(a1);
	v16 = (cx.fp as u64).wrapping_add(524);
	(((v16 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	v21 = (cx.fp as u64).wrapping_add(528);
	(((v21 as u64)) as *mut u32).write_unaligned(64u32);
	v23 = 4u32.wrapping_mul(a1);
	v26 = (64u32.wrapping_add(v23).wrapping_add(63u32) & v9);
	v27 = (cx.fp as u64).wrapping_add(532);
	(((v27 as u64)) as *mut u32).write_unaligned(v26);
	v31 = (v26.wrapping_add(v23).wrapping_add(63u32) & v9);
	v32 = (cx.fp as u64).wrapping_add(536);
	(((v32 as u64)) as *mut u32).write_unaligned(v31);
	v36 = (v31.wrapping_add(v23).wrapping_add(63u32) & v9);
	v37 = (cx.fp as u64).wrapping_add(540);
	(((v37 as u64)) as *mut u32).write_unaligned(v36);
	v39 = (((v16 as u64)) as *const u32).read_unaligned();
	v44 = (v36.wrapping_add(4u32.wrapping_mul(v39.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v45 = (cx.fp as u64).wrapping_add(544);
	(((v45 as u64)) as *mut u32).write_unaligned(v44);
	v47 = (((v16 as u64)) as *const u32).read_unaligned();
	v52 = (v44.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))).wrapping_add(63u32) & v9);
	v53 = (cx.fp as u64).wrapping_add(548);
	(((v53 as u64)) as *mut u32).write_unaligned(v52);
	v57 = (v52.wrapping_add(v23).wrapping_add(63u32) & v9);
	v58 = (cx.fp as u64).wrapping_add(552);
	(((v58 as u64)) as *mut u32).write_unaligned(v57);
	v62 = (v57.wrapping_add(v23).wrapping_add(63u32) & v9);
	v63 = (cx.fp as u64).wrapping_add(556);
	(((v63 as u64)) as *mut u32).write_unaligned(v62);
	v67 = (v62.wrapping_add(v23).wrapping_add(63u32) & v9);
	v68 = (cx.fp as u64).wrapping_add(560);
	(((v68 as u64)) as *mut u32).write_unaligned(v67);
	v71 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v74 = (v67.wrapping_add(v71).wrapping_add(63u32) & v9);
	v75 = (cx.fp as u64).wrapping_add(564);
	(((v75 as u64)) as *mut u32).write_unaligned(v74);
	v79 = (v74.wrapping_add(v23).wrapping_add(63u32) & v9);
	v80 = (cx.fp as u64).wrapping_add(568);
	(((v80 as u64)) as *mut u32).write_unaligned(v79);
	v84 = (v79.wrapping_add(v71).wrapping_add(63u32) & v9);
	v85 = (cx.fp as u64).wrapping_add(572);
	(((v85 as u64)) as *mut u32).write_unaligned(v84);
	v87 = (cx.fp as u64).wrapping_add(3072);
	core::ptr::copy((v8 as u64) as *const u8, (v87 as u64) as *mut u8, 64);
	return ;
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad079b7b07bbab01(cx: Cx) {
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
	i250848b70041b2a4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad20b9095610d7df(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v150: R<2>;
	let mut v151: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v255: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v312: R<2>;
	let mut v313: i64;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v360: R<1>;
	let mut v529: bool;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v367: bool;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v511: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v408: R<1>;
	let mut v425: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: u64;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v507: R<1>;
	let mut v491: u32;
	let mut v475: R<2>;
	let mut v468: R<2>;
	let mut v469: u32;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v485: u32;
	let mut v489: R<1>;
	let mut v470: R<2>;
	let mut v471: i64;
	let mut v473: R<2>;
	let mut v497: u32;
	let mut v500: u32;
	'b3: {
		v13 = k;
		v43 = fla((cx.fp as u64).wrapping_add(512), 80);
		v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
		ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 7] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
		v53 = a0.wrapping_add(316u64);
		v54 = fla((cx.fp as u64).wrapping_add(564), 80);
		v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla((cx.fp as u64).wrapping_add(556), 80);
		v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla((cx.fp as u64).wrapping_add(560), 80);
		v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla((cx.fp as u64).wrapping_add(576), 80);
			v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v151 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 1])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words1(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = i37c052189a20996d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v175 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
					v178 = v175;
					break 'b20;
				} else {
					v178 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v179 = v178;
				v180 = and_r(v101, v179);
				v181 = any(&v180);
				if v181 {
					v183 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v183);
					v185 = orr_r(v100, v180);
					v188 = v185;
					break 'b25;
				} else {
					v188 = v100;
					break 'b25;
				}
			}
			v189 = bic_r(v101, v188);
			v190 = any(&v189);
			if v190 {
				v192 = ibb0f333e1aa561c9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v189, splat64(a0 as u64), v43);
				v193 = v192;
				v194 = and_r(v189, v193);
				v195 = orr_r(v188, v194);
				v196 = bic_r(v189, v195);
				v197 = any(&v196);
				if v197 {
					v200 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v200 == 0u32)) {
						return ;
					} else {
						if v197 {
							(v208, v209) = (v196, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v210 = any(&v208);
									if v210 {
										'b40: {
											v212 = (((v72 as u64)) as *const u32).read_unaligned();
											v213 = clt_r(v209, splat(v212 as u32));
											v214 = v213;
											v215 = and_r(v208, v214);
											v216 = fla((cx.fp as u64).wrapping_add(568), 80);
											v217 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
											v219 = and_r(v213, clt_r(v209, v217));
											v220 = v219;
											v221 = and_r(v208, v220);
											v222 = any(&v221);
											if v222 {
												v225 = fla((cx.fp as u64).wrapping_add(536), 80);
												v226 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
												v229 = lda_u8(add64(v226, cat_w(v209, R([vdupq_n_u32(0); 1]))), v221);
												v230 = v229;
												v232 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v239 = bsl_r(v221, ceq_r(v230, and_r((lo::<1, 2>(shrv64(splat64(v232 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v209), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v219);
												v242 = v239;
												break 'b40;
											} else {
												v242 = v219;
												break 'b40;
											}
										}
										v243 = v242;
										v244 = and_r(v208, v243);
										v245 = any(&v244);
										if v245 {
											v248 = bsl_r(v244, add_r(v209, splat(1u32 as u32)), v209);
											v249 = bic_r(v244, v195);
											(v208, v209) = (v249, v248);
											continue 'l34;
										} else {
											(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
											break 'b39;
										}
									} else {
										(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v255 = any(&v252);
										if v255 {
											v261 = clt_r(v253, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v252, v262);
											v264 = (((base_on(&v263, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v267 = and_r(v261, clt_r(v209, splat(v264 as u32)));
											v268 = and_r(v252, v267);
											v269 = any(&v268);
											if v269 {
												'b54: {
													v272 = ceq_r(v253, splat(1u32 as u32));
													v273 = v272;
													v274 = and_r(v268, v273);
													v275 = (((base_on(&v274, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v277 = and_r(v272, splat(if ((v275 == 1u32)) { u32::MAX } else { 0 }));
													v278 = v277;
													v279 = and_r(v268, v278);
													v280 = fla((cx.fp as u64).wrapping_add(544), 80);
													v281 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v283 = and_r(v277, ne64(v281, splat64(0u64 as u64)));
													v284 = v283;
													v285 = and_r(v268, v284);
													v286 = fla((cx.fp as u64).wrapping_add(552), 80);
													v287 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
													v290 = and_r(v283, cne_r(v287, splat(2u32 as u32)));
													v291 = and_r(v268, v290);
													v292 = any(&v291);
													if v292 {
														v295 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
														v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v301 = i5296aa4eb0c132ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v291, v295, splat(((((v297.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v303 = ne64(v301, splat64(0u64 as u64));
														v304 = and_r(v291, v303);
														v305 = any(&v304);
														if v305 {
															'b62: {
																v312 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v313 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, a0, 0u32);
																v314 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v315 = (l64(v301)[first(&v304) & 7] as u64);
																v317 = eq64(v301, splat64(v315 as u64));
																v318 = bic_r(v304, v317);
																v319 = any(&v318);
																if v319 {
																	i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v301, splat64(v313 as u64));
																	v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																} else {
																	i6d9bd31146c082b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v315, v313);
																	v327 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v304, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v332 = a0.wrapping_add(340u64);
															v334 = add64(v301, splat64(136u64 as u64));
															v335 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
															v337 = sub64(v334, v335);
															(((v332 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v337); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v304)] as u32));
															v341 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words1(v341)[last(&v304)] as u32));
															v343 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v344 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words1(v344)[last(&v304)] as u32));
															v346 = orr_r(v254, v304);
															v308 = v346;
															break 'b54;
														} else {
															v308 = v254;
															break 'b54;
														}
													} else {
														v308 = v254;
														break 'b54;
													}
												}
												'b64: {
													v309 = bic_r(v268, v308);
													v310 = any(&v309);
													if v310 {
														v348 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v309, 80);
														v350 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v351 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v352 = v351;
														v353 = bic_r(v309, v352);
														v354 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v356 = lda_u32(add64(v354, splat64(36u64 as u64)), v353);
														v357 = bsl_r(v353, v356, splat(0u32 as u32));
														(v364, v365, v366) = (v309, splat(0u32 as u32), v308);
														'l63: loop {
															v367 = any(&v364);
															if v367 {
																v370 = clt_r(v365, v357);
																v371 = and_r(v364, v370);
																v372 = any(&v371);
																if v372 {
																	v375 = (words1(v365)[first(&v371) & 7] as u32);
																	v376 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v371, v43, v375);
																	v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v371);
																	v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v371);
																	v382 = ceq_r(v253, splat(0u32 as u32));
																	v383 = and_r(v371, v382);
																	v384 = bic_r(v371, v382);
																	v385 = ceq_r(v380, splat(2u32 as u32));
																	v386 = v385;
																	v387 = and_r(v383, v386);
																	v388 = (((base_on(&v387, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v391 = and_r(and_r(v385, cge_r(v378, splat(v388 as u32))), splat(1));
																	v392 = ceq_r(v380, splat(0u32 as u32));
																	v393 = v392;
																	v394 = and_r(v384, v393);
																	v395 = (((base_on(&v394, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v400 = cne_r(bsl_r(v384, and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1)), v391), R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v371, splat(0u32 as u32), v400);
																	'l76: loop {
																		'b81: {
																			v406 = any(&v403);
																			if v406 {
																				v417 = (((v72 as u64)) as *const u32).read_unaligned();
																				v420 = and_r(clt_r(v404, splat(v417 as u32)), v405);
																				v421 = and_r(v403, v420);
																				v422 = any(&v421);
																				if v422 {
																					v425 = add64(v376, splat64(8u64 as u64));
																					v429 = lda_u16(add64(v425, cat_w(mul_r(splat(2u32 as u32), v404), R([vdupq_n_u32(0); 1]))), v421);
																					v430 = v429;
																					v432 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v439 = bsl_r(v421, ceq_r(v430, and_r((lo::<1, 2>(shrv64(splat64(v432 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v404), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v405);
																					v440 = bic_r(v421, v366);
																					v441 = any(&v440);
																					if v441 {
																						v445 = bsl_r(v440, add_r(v404, splat(1u32 as u32)), v404);
																						(v403, v404, v405) = (v440, v445, v439);
																						continue 'l76;
																					} else {
																						v408 = v439;
																						break 'b81;
																					}
																				} else {
																					v408 = v405;
																					break 'b81;
																				}
																			} else {
																				v408 = v405;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v409 = bic_r(v371, v366);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v366);
																			v415 = any(&v414);
																			if v415 {
																				'b89: {
																					v448 = and_r(v414, v382);
																					v449 = any(&v448);
																					if v449 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i2c7007aee2417bd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v448, splat64(a0 as u64), v376);
																						v458 = orr_r(v366, v448);
																						v461 = v458;
																						break 'b89;
																					} else {
																						v461 = v366;
																						break 'b89;
																					}
																				}
																				v462 = bic_r(v414, v412);
																				v463 = bic_r(v462, v461);
																				v464 = any(&v463);
																				if v464 {
																					'b98: {
																						if v464 {
																							v491 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v491)) {
																								(v468, v469) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																									v471 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, a0, v469);
																									v473 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v470, 0u32, v468, splat64(((v471 as u64)) as u64));
																									if v464 {
																										v497 = v469.wrapping_add(1u32);
																										if v464 {
																											v500 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v497 < v500)) {
																												(v468, v469) = (v473, v497);
																												continue 'l99;
																											} else {
																												v475 = v473;
																												break 'b98;
																											}
																										} else {
																											v475 = v473;
																											break 'b98;
																										}
																									} else {
																										v475 = v473;
																										break 'b98;
																									}
																								}
																							} else {
																								v475 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v475 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v476 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																					v477 = (words1(v365)[first(&v463) & 7] as u32);
																					v478 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v476, 0u32, v477, v475);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v365)[last(&v463)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v478, (32u64 as u32) % 64))))[last(&v463)] as u32));
																					v485 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v485 as u32), (lo::<1, 2>(v478))))[last(&v463)] as u32));
																					v489 = orr_r(v461, v463);
																					v452 = v489;
																					break 'b88;
																				} else {
																					v452 = v461;
																					break 'b88;
																				}
																			} else {
																				v452 = v366;
																				break 'b88;
																			}
																		}
																		v453 = bic_r(v371, v452);
																		v454 = any(&v453);
																		if v454 {
																			v507 = bsl_r(v453, add_r(v365, splat(1u32 as u32)), v365);
																			(v364, v365, v366) = (v453, v507, v452);
																			continue 'l63;
																		} else {
																			v360 = v452;
																			break 'b64;
																		}
																	}
																} else {
																	v360 = v366;
																	break 'b64;
																}
															} else {
																v360 = v366;
																break 'b64;
															}
														}
													} else {
														v360 = v308;
														break 'b64;
													}
												}
												v361 = bic_r(v268, v360);
												v362 = any(&v361);
												if v362 {
													v511 = bsl_r(v361, add_r(v253, splat(1u32 as u32)), v253);
													(v252, v253, v254) = (v361, v511, v360);
													continue 'l39;
												} else {
													v257 = v360;
													break 'b47;
												}
											} else {
												v257 = v254;
												break 'b47;
											}
										} else {
											v257 = v254;
											break 'b47;
										}
									}
									v258 = bic_r(v196, v257);
									v259 = any(&v258);
									if v259 {
										v515 = ceq_r(v209, splat(0u32 as u32));
										v516 = and_r(v258, v515);
										v517 = orr_r(v257, v516);
										v518 = bic_r(v258, v517);
										v519 = any(&v518);
										if v519 {
											v522 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
											v523 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
											(v526, v527, v528) = (v518, v522, v523);
											'l61: loop {
												'b73: {
													v529 = any(&v526);
													if v529 {
														v537 = clt_r(v527, v528);
														v538 = and_r(v526, v537);
														v539 = any(&v538);
														if v539 {
															v543 = R(core::array::from_fn(|r| vshlq_u32(add_r(v527, v528).0[r], vdupq_n_s32(-1))));
															v544 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v538, splat64(a0 as u64), v43, v543, v209);
															v546 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v544.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v547 = and_r(v538, v546);
															v548 = bic_r(v538, v546);
															v550 = bsl_r(v547, add_r(v543, splat(1u32 as u32)), v527);
															v551 = bsl_r(v548, v543, v528);
															v552 = bic_r(v538, v517);
															(v526, v527, v528) = (v552, v550, v551);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v518)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v527)[last(&v518)] as u32));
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

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8ade38a3690157(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v132 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v133 as u64), v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v145 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v146 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v147 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v148 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v150 = lda_u32(add64(v144, splat64(36u64 as u64)), v99);
				v152 = cne_r(v150, splat(0u32 as u32));
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, v146, v148);
				v155 = fla((cx.fp as u64).wrapping_add(20152), 216);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 216);
				v157 = ib42a3fa8a922405d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v156);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v159 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v161 = lda_u32(add64(v159, splat64(4u64 as u64)), v99);
				v164 = clt_r(v80, mul_r(v157, v161));
				v165 = and_r(v99, v164);
				v166 = any(&v165);
				if v166 {
					v169 = fla((cx.fp as u64).wrapping_add(45056), 480);
					ibc86caf6d0145066(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v165, v111, splat64(v129 as u64));
					v171 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v165, 480);
					i18fe6db282162762(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v165, v111, splat64(v129 as u64), v169, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v177 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v179 = lda_u32(add64(v177, splat64(0u64 as u64)), v99);
				v181 = clt_r(v80, v179);
				v182 = and_r(v99, v181);
				v183 = any(&v182);
				if v183 {
					ic841fdcef0794373(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v182, v111, v117, splat64(v129 as u64), v80);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v188 = fla((cx.fp as u64).wrapping_add(60416), 216);
				if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
				v190 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v99, 216);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v193 = fla((cx.fp as u64).wrapping_add(67328), 216);
				if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v99, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v198 = add_r(v192, v197);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v200 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v99);
				v205 = clt_r(v80, mul_r(v198, v202));
				v206 = and_r(v99, v205);
				v207 = any(&v206);
				if v207 {
					v209 = fla((cx.fp as u64).wrapping_add(74240), 480);
					ibc86caf6d0145066(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v206, v111, splat64(v129 as u64));
					v211 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v206, 480);
					i6a22c92e88f2b5be(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v206, splat64(v129 as u64), v130, v209, v154, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v216 = fla((cx.fp as u64).wrapping_add(89600), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v99, 216);
			v219 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v220 = fla((cx.fp as u64).wrapping_add(96512), 480);
			ibc86caf6d0145066(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v129 as u64));
			v222 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v99, 480);
			v225 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v229 = clt_r(v80, mul_r(v219, add_r(v225, splat(1u32 as u32))));
			v230 = and_r(v99, v229);
			v231 = any(&v230);
			if v231 {
				v233 = fla((cx.fp as u64).wrapping_add(111872), 480);
				ibc86caf6d0145066(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v230, v111, splat64(v129 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v230, 480);
				i51f3b868f4f7da2c(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v230, splat64(v129 as u64), v130, v233, v154, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

