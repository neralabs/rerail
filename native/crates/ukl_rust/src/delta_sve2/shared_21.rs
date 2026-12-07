//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3cd7e2ab2c26ab51(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = ia8bade4ff0fb73ad(cx, fp.wrapping_add(1024), v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3ce381967fea877e(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i27c2570fe314213f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_tuple`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3cee92d6141edc40(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u64;
	v0 = k;
	v11 = (fp as u64).wrapping_add(45568);
	v12 = (fp as u64).wrapping_add(84480);
	i6f3ef078046539a1(cx, fp.wrapping_add(65024), v0, a0, a1, a4, a6, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v11.wrapping_sub(v12));
	v15 = (fp as u64).wrapping_add(8704);
	core::ptr::copy((v11 as u64) as *const u8, (v15 as u64) as *mut u8, 296);
	v17 = (fp as u64).wrapping_add(8984);
	(((v17 as u64)) as *mut u64).write_unaligned(a2);
	v19 = (fp as u64).wrapping_add(8992);
	(((v19 as u64)) as *mut u64).write_unaligned(a3);
	v21 = (fp as u64).wrapping_add(27648);
	v22 = a7.wrapping_add(v21);
	core::ptr::copy((v15 as u64) as *const u8, (v22 as u64) as *mut u8, 296);
	return ;
}

/// `wv_grp`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d33c41fcc614dd6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64) -> u32 {
	let mut v4: R<2>;
	let mut v24: u32;
	let mut v30: i64;
	let mut v32: u32;
	let mut v38: i64;
	let mut v62: u32;
	let mut v43: u32;
	let mut v49: i64;
	let mut v51: bool;
	let mut v52: u32;
	let mut v58: i64;
	let mut v59: u32;
	let mut v68: bool;
	let mut v87: u32;
	let mut v73: i64;
	let mut v74: i64;
	let mut v75: bool;
	let mut v78: bool;
	let mut v88: bool;
	let mut v92: u32;
	let mut v93: u32;
	'b3: {
		v4 = k;
		(((a4 as u64)) as *mut u8).write_unaligned((false as u8));
		(((a6 as u64)) as *mut u8).write_unaligned((false as u8));
		(((a8 as u64)) as *mut u8).write_unaligned((false as u8));
		v24 = i6ba0896fd127fe4f(cx, fp.wrapping_add(3584), v4, a0, a1);
		v30 = (((a0.wrapping_add(((v24.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(4u32))) as u64))) as u64)) as *const i64).read_unaligned();
		(((a5 as u64)) as *mut i64).write_unaligned(v30);
		v32 = i6ba0896fd127fe4f(cx, fp.wrapping_add(3584), v4, a0, a1);
		v38 = (((a0.wrapping_add(((v32.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(7u32))) as u64))) as u64)) as *const i64).read_unaligned();
		(((a7 as u64)) as *mut i64).write_unaligned(v38);
		if ((a3 == 6u32)) {
			v62 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v43 = i6ba0896fd127fe4f(cx, fp.wrapping_add(3584), v4, a0, a1);
				v49 = (((a0.wrapping_add(((v43.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(0u32))) as u64))) as u64)) as *const i64).read_unaligned();
				v51 = (((v49 & (2i64 as i64))) != (0i64 as i64));
				v52 = i6ba0896fd127fe4f(cx, fp.wrapping_add(3584), v4, a0, a1);
				v58 = (((a0.wrapping_add(((v52.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(8u32))) as u64))) as u64)) as *const i64).read_unaligned();
				v59 = (v58 as u32);
				if ((v59 == 1u32)) {
					(((a4 as u64)) as *mut u8).write_unaligned((v51 as u8));
					break 'b6;
				} else {
					if ((v59 == 2u32)) {
						(((a8 as u64)) as *mut u8).write_unaligned((true as u8));
						break 'b6;
					} else {
						'b14: {
							if v51 {
								v73 = (((a5 as u64)) as *const i64).read_unaligned();
								v74 = (((a7 as u64)) as *const i64).read_unaligned();
								v75 = (v73 == v74);
								v78 = v75;
								break 'b14;
							} else {
								v78 = v51;
								break 'b14;
							}
						}
						if ((!v78)) {
							(((a4 as u64)) as *mut u8).write_unaligned((v51 as u8));
							(((a6 as u64)) as *mut u8).write_unaligned((true as u8));
							break 'b6;
						} else {
							break 'b6;
						}
					}
				}
			}
			'b13: {
				v68 = ((((a4 as u64)) as *const u8).read_unaligned() != 0);
				if v68 {
					v87 = 1u32;
					break 'b13;
				} else {
					v87 = 0u32;
					break 'b13;
				}
			}
			'b19: {
				v88 = ((((a6 as u64)) as *const u8).read_unaligned() != 0);
				if v88 {
					v92 = 1u32;
					break 'b19;
				} else {
					v92 = 0u32;
					break 'b19;
				}
			}
			v93 = v87.wrapping_add(v92);
			v62 = v93;
			break 'b3;
		}
	}
	return v62;
}

/// `cache_reindex`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3d9ff05217b9b6d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v6: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v137 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v137 != 4294967295u32)) {
								ia69ae05b2b9a1b17(cx, fp.wrapping_add(2048), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					v147 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v151 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
					v152 = v126.wrapping_add(32u32);
					v154 = 4u32.wrapping_mul(v147).wrapping_add(7u32);
					v157 = v152.wrapping_add(((v154 & ((!7u32)))));
					v159 = v157.wrapping_add(8u32.wrapping_mul(v151));
					if ((v159 <= v126)) {
						return ;
					} else {
						if v77 {
							if ((v159 < v57)) {
								v126 = v159;
								continue 'l30;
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
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3dc8b635c4f49afb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v59: u32;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i3e5a1de908f58da4(cx, fp.wrapping_add(27648), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(27648), v2, v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v2, a0, v24);
		v26 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v28 = (((v26 as u64)) as *const u64).read_unaligned();
		v30 = (((v28.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v34 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v11 as u64) as *const u8, (v34 as u64) as *mut u8, 216);
			v36 = (fp as u64).wrapping_add(27832);
			v37 = (((v36 as u64)) as *const u64).read_unaligned();
			v39 = (((v37.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v39.wrapping_add(8u32);
			v41 = (fp as u64).wrapping_add(25600);
			v42 = (fp as u64).wrapping_add(37376);
			ibfb62eabf996964c(cx, fp.wrapping_add(27648), v2, v11, v41.wrapping_sub(v42));
			v45 = (((v41 as u64)) as *const u32).read_unaligned();
			v46 = (fp as u64).wrapping_add(26368);
			ibfb62eabf996964c(cx, fp.wrapping_add(27648), v2, v11, v46.wrapping_sub(v42));
			v50 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v50);
			core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
			v53 = (((v26 as u64)) as *const u64).read_unaligned();
			v55 = (((v53.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v56 = v51.wrapping_mul(v55);
			if ((v40 > v56)) {
				v59 = v40;
				break 'b3;
			} else {
				v59 = v56;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3dd00b8341707bff(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v60 = ia215259217eebe44(cx, fp.wrapping_add(20480), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v49) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v113 = v68.wrapping_add(8u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v51, v114);
					v117 = (((v71.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v119 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v51, ((v117 as u32)));
					ib780295b9106046b(cx, fp.wrapping_add(20480), v103, v115, v119);
					v121 = (((v113 as u64)) as *const u32).read_unaligned();
					v122 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v51, v121);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v103, v59, v123);
					v126 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v103, v122, v126);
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

/// `merge_ixplaces_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3df006dbea2dc9ba(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(73216);
	i9c8e94a77e689ade(cx, fp.wrapping_add(56320), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(56320), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(56320), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v106 = fla((fp as u64).wrapping_add(19968), 216);
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(76288);
				i1823c025cb38e480(cx, fp.wrapping_add(56320), v103, v53, v68, v71, false, v107.wrapping_sub(v108));
				v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v113 = v68.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = if4d177b29973b08b(cx, fp.wrapping_add(56320), v103, v53, v114);
				v116 = fla((fp as u64).wrapping_add(33792), 64);
				v117 = (fp as u64).wrapping_add(33792);
				v118 = (fp as u64).wrapping_add(59392);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(56320), v103, v115, v112, v117.wrapping_sub(v118));
				v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v123 = (((v113 as u64)) as *const u32).read_unaligned();
				v124 = if4d177b29973b08b(cx, fp.wrapping_add(56320), v103, v53, v123);
				v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = if4d177b29973b08b(cx, fp.wrapping_add(56320), v103, v53, v126);
				v128 = fla((fp as u64).wrapping_add(56320), 64);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v130 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
				v133 = fla((fp as u64).wrapping_add(38144), 104);
				v134 = (fp as u64).wrapping_add(38144);
				v135 = (fp as u64).wrapping_add(70144);
				i5034a73bdd5b3a4e(cx, fp.wrapping_add(56320), v103, splat64(v127 as u64), v106, v132, v134.wrapping_sub(v135));
				v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v142 = fla((fp as u64).wrapping_add(44800), 20);
				v143 = (fp as u64).wrapping_add(44800);
				v144 = (fp as u64).wrapping_add(66048);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(56320), v103, v106, v143.wrapping_sub(v144));
				v147 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
				v148 = fla((fp as u64).wrapping_add(45568), 20);
				v149 = (fp as u64).wrapping_add(45568);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(56320), v103, v106, v149.wrapping_sub(v144));
				v153 = ld_u32(((fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v154 = add_r(v147, v153);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v156 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v158 = lda_u32_o(add64(v156, splat64(4u64 as u64)), v103);
				v161 = clt_r(v94, mul_r(v154, v158));
				v162 = and_r(v103, v161);
				v163 = any(&v162);
				if v163 {
					v166 = fla((fp as u64).wrapping_add(46336), 288);
					v167 = (fp as u64).wrapping_add(46336);
					v168 = (fp as u64).wrapping_add(81408);
					i8f58991025432f93(cx, fp.wrapping_add(56320), v162, v106, splat64(v124 as u64), v167.wrapping_sub(v168));
					v172 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v162);
					v174 = cne_r(v172, splat(0u32 as u32));
					v175 = bic_r(v162, v174);
					ic39f9d469d9f8ead(cx, fp.wrapping_add(56320), v162, splat64(v124 as u64), v133, v166, bsl_r(v175, v139, v141), v94);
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

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3e182bd4706a1839(cx: Cx) {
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
	i0a7371189a66e188(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3e431f980d0093af(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	v2 = k;
	v17 = add64(a2, splat64(32u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = { let w0 = words2(a4); let w1 = words2(v19); let mut _o = [0u32; 8]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = { let w0 = words2(a4); let w1 = words2(v22); let mut _o = [0u32; 8]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v24 = i71ed6b5a8fea791d(cx, fp.wrapping_add(15872), v2, a0, a2, v20);
	v25 = i71ed6b5a8fea791d(cx, fp.wrapping_add(26112), v2, a0, a2, v20);
	v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(24u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 2]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 2]))), v64);
						v87 = lo::<2, 4>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v51 = lda_u32_o(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v33);
			v55 = lo::<2, 4>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32_o(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 2]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `src_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3e5a1de908f58da4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<2>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v113: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v136: u32;
	let mut v139: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = (fp as u64).wrapping_add(19968);
		v66 = a4.wrapping_add(v65);
		v67 = v66.wrapping_add(0u64);
		v68 = v29.wrapping_add(0u64);
		core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
		(((v66.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v66.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v66.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v39);
		(((v66.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((v66.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v66.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v40);
		(((v66.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v64);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (v90, 0u32, 0u32);
				'l11: loop {
					v97 = (fp as u64).wrapping_add(14592);
					v98 = (fp as u64).wrapping_add(35840);
					i87bb1c38cda67415(cx, fp.wrapping_add(27136), v5, a0, v94, v97.wrapping_sub(v98));
					v102 = (((v97.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = (((v97.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v106 = (((v97.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = v104.wrapping_sub(v102);
					v108 = i5b2b9be2d0159a11(cx, fp.wrapping_add(27136), v5, v97);
					v110 = v95.wrapping_add(v107.wrapping_add(v108));
					v111 = any(&v5);
					if v111 {
						v136 = v96.wrapping_add(1u32);
						if v111 {
							v139 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v136 < v139)) {
								(v94, v95, v96) = (v106, v110, v136);
								continue 'l11;
							} else {
								v113 = v110;
								break 'b12;
							}
						} else {
							v113 = v110;
							break 'b12;
						}
					} else {
						v113 = v110;
						break 'b12;
					}
				}
			} else {
				v113 = 0u32;
				break 'b12;
			}
		}
		v114 = (fp as u64).wrapping_add(19968);
		v115 = a4.wrapping_add(v114);
		v116 = v115.wrapping_add(0u64);
		v117 = v29.wrapping_add(0u64);
		core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 176);
		(((v115.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v115.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(v34);
		(((v115.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v89);
		(((v115.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v49);
		(((v115.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v51);
		(((v115.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v53);
		(((v115.wrapping_add(212u64) as u64)) as *mut u32).write_unaligned(v113);
		return ;
	}
}

/// `kill_rank`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3efe414146f6fdb3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i1859da779e566214(cx, fp.wrapping_add(2560), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f10dcbdca618601(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v0 = k;
	v26 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = v26.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
	v30 = fla((fp as u64).wrapping_add(19456), 296);
	v31 = add64(splat64(a11 as u64), v30);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 296), [(v26.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 296), [(v28 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	return ;
}

/// `wave_gate_pick`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f41e1ceb93ad102(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ib02a81cf05cc7318(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f426540eb2925ff(cx: Cx) {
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
	ifc786ae5ffc8594a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f5b410517674afb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v18: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v96: R<4>;
	let mut v98: u32;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v183: u64;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v28 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v29 = (fp as u64).wrapping_add(9728);
		v30 = (fp as u64).wrapping_add(69120);
		i32ac44ef0875a4aa(cx, fp.wrapping_add(41472), v2, a0, a1, a2, a3, a4, a6, a7, v29.wrapping_sub(v30));
		v33 = fla((fp as u64).wrapping_add(9728), 296);
		v34 = (l64(v33)[first(&v2) & 7] as u64);
		core::ptr::copy((v34 as u64) as *const u8, (v29 as u64) as *mut u8, 296);
		v38 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i600f7c89bea43ea9(cx, fp.wrapping_add(41472), v43, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v49, v50) = (v43, v46);
			break 'b3;
		} else {
			(v49, v50) = (v14, splat(v18 as u32));
			break 'b3;
		}
	}
	'b8: {
		v51 = bic_r(v2, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v54 = i5faff48d352b866a(cx, fp.wrapping_add(41472), v51, a1, a7, a8, a9);
				v55 = v54;
				v56 = and_r(v51, v55);
				v57 = any(&v56);
				if v57 {
					v62 = ceq_r(v38, splat(3u32 as u32));
					v65 = orr_r(v62, ceq_r(v38, splat(4u32 as u32)));
					v66 = and_r(v56, v65);
					v67 = bsl_r(v66, splat(1u32 as u32), v50);
					v68 = orr_r(v49, v66);
					v69 = bic_r(v56, v68);
					v70 = any(&v69);
					if v70 {
						'b16: {
							v78 = cne_r(v38, splat(1u32 as u32));
							v81 = and_r(v78, cne_r(v38, splat(2u32 as u32)));
							v82 = and_r(v69, v81);
							v83 = any(&v82);
							if v83 {
								v86 = i600f7c89bea43ea9(cx, fp.wrapping_add(41472), v82, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v87 = bsl_r(v82, v86, v67);
								v88 = orr_r(v68, v82);
								(v91, v92) = (v88, v87);
								break 'b16;
							} else {
								(v91, v92) = (v68, v67);
								break 'b16;
							}
						}
						v93 = bic_r(v69, v91);
						v94 = any(&v93);
						if v94 {
							v96 = fla((fp as u64).wrapping_add(28928), 4);
							v98 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v102 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v98 as u32), a8), splat(1u32 as u32))));
							v105 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v93, v102), 1);
							{ let v = v105; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v107 = fla((fp as u64).wrapping_add(29184), 184);
							v108 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v109 = fla((fp as u64).wrapping_add(35072), 184);
							v110 = (fp as u64).wrapping_add(35072);
							v111 = (fp as u64).wrapping_add(59904);
							if5d1c5db3e2feaeb(cx, fp.wrapping_add(41472), v93, a0, a2, v108, a3, v28, v110.wrapping_sub(v111));
							cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(35072), &v93, 184);
							v115 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v119 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v115), splat(0u32 as u32))));
							v122 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v119), 1);
							v124 = i99e918b8b517d08f(cx, fp.wrapping_add(41472), v93, splat64(v29 as u64), a8, v107, v122, a9);
							v125 = bsl_r(v93, v124, v92);
							v126 = orr_r(v91, v93);
							(v73, v74) = (v126, v125);
							break 'b11;
						} else {
							(v73, v74) = (v91, v92);
							break 'b11;
						}
					} else {
						(v73, v74) = (v68, v67);
						break 'b11;
					}
				} else {
					(v73, v74) = (v49, v50);
					break 'b11;
				}
			}
			v75 = bic_r(v51, v73);
			v76 = any(&v75);
			if v76 {
				'b21: {
					v130 = ceq_r(v38, splat(1u32 as u32));
					v131 = and_r(v75, v130);
					v132 = any(&v131);
					if v132 {
						v135 = iabd5db2ac234c16a(cx, fp.wrapping_add(41472), v131, v29, a8, a9);
						v136 = bsl_r(v131, v135, v74);
						v137 = orr_r(v73, v131);
						(v140, v141) = (v137, v136);
						break 'b21;
					} else {
						(v140, v141) = (v73, v74);
						break 'b21;
					}
				}
				v142 = bic_r(v75, v140);
				v143 = any(&v142);
				if v143 {
					'b26: {
						v146 = ceq_r(v38, splat(2u32 as u32));
						v147 = and_r(v142, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(28928), 4);
							v183 = (fp as u64).wrapping_add(28928);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v147, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v153 = fla((fp as u64).wrapping_add(29184), 4);
							{ let p = ((fp as u64).wrapping_add(29184)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v147.0[r], v.0[r], o)); } }
							v155 = ie592bfa331e83ed0(cx, fp.wrapping_add(41472), v147, splat64(v29 as u64), a8, a9, v183, v153);
							v156 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(28928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v157 = bsl_r(v147, v156, v141);
							v158 = orr_r(v140, v147);
							(v161, v162) = (v158, v157);
							break 'b26;
						} else {
							(v161, v162) = (v140, v141);
							break 'b26;
						}
					}
					v163 = bic_r(v142, v161);
					v164 = any(&v163);
					if v164 {
						v166 = ceq_r(v38, splat(3u32 as u32));
						v168 = orr_r(v166, ceq_r(v38, splat(4u32 as u32)));
						v171 = orr_r(v168, ceq_r(v38, splat(10u32 as u32)));
						v172 = and_r(v163, v171);
						v173 = bsl_r(v172, splat(1u32 as u32), v162);
						v174 = orr_r(v161, v172);
						v175 = bic_r(v163, v174);
						v176 = any(&v175);
						if v176 {
							v179 = i600f7c89bea43ea9(cx, fp.wrapping_add(41472), v175, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v180 = bsl_r(v175, v179, v173);
							v60 = v180;
							break 'b8;
						} else {
							v60 = v173;
							break 'b8;
						}
					} else {
						v60 = v162;
						break 'b8;
					}
				} else {
					v60 = v141;
					break 'b8;
				}
			} else {
				v60 = v74;
				break 'b8;
			}
		} else {
			v60 = v50;
			break 'b8;
		}
	}
	return v60;
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f7124a4322a8186(cx: Cx) {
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
	ic2605a5c27deb87a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f892d1b2c0d71a2(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `live_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f97a0824087dc4e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v16: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = (fp as u64).wrapping_add(7680);
						v27 = (fp as u64).wrapping_add(22528);
						ib96f4408062a99c9(cx, fp.wrapping_add(13824), v21, a0, v10, v26.wrapping_sub(v27));
						v31 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v32 = bsl_r(v21, v31, v11);
						v33 = i416a9260040de69d(cx, fp.wrapping_add(13824), v21, splat64(a0 as u64), v25, a2);
						v34 = cne_r(v33, splat(4294967295u32 as u32));
						v35 = v34;
						v36 = and_r(v21, v35);
						v37 = any(&v36);
						if v37 {
							v40 = ide4a2a827b89c381(cx, fp.wrapping_add(13824), v36, a0, a1, v33);
							v41 = bsl_r(v36, v40, v34);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v34;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = and_r(v21, v45);
					v47 = bsl_r(v46, v33, v12);
					v48 = orr_r(v13, v46);
					v49 = bic_r(v21, v48);
					v50 = bsl_r(v49, v32, v10);
					(v9, v10, v11, v12, v13) = (v49, v50, v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `phase_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3fc014bc0e759423(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v13: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v321: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v319: u64;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v275: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: u64;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v321 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v321 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v98, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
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
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v319 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words2(v42)[first(&v13) & 7] as u32);
		v79 = (words2(v77)[first(&v13) & 7] as u32);
		v80 = (words2(v48)[first(&v13) & 7] as u32);
		v81 = ic5c3343173815b4a(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v319, v78, v79, v80);
		v82 = (words2(v45)[first(&v13) & 7] as u32);
		v83 = i4243c753ffc7f90d(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v13) & 7] as u32);
		v85 = i4243c753ffc7f90d(cx, fp.wrapping_add(23552), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							v146 = (fp as u64).wrapping_add(20480);
							v147 = (fp as u64).wrapping_add(32256);
							if143cf791fb7c414(cx, fp.wrapping_add(23552), v126, a0, v130, v146.wrapping_sub(v147));
							break 'b16;
						} else {
							v151 = (fp as u64).wrapping_add(20480);
							v152 = (fp as u64).wrapping_add(32256);
							ib96f4408062a99c9(cx, fp.wrapping_add(23552), v126, v132, v130, v151.wrapping_sub(v152));
							break 'b16;
						}
					}
					v157 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v158 = lda_u32(v122, v126);
					v159 = lda_u32(v122, v126);
					v160 = if7c502eb9662b5bd(cx, fp.wrapping_add(23552), v126, a0, v159);
					v162 = lda_u64_o(add64(v160, splat64(336u64 as u64)), v126);
					v163 = lo::<2, 4>(v162);
					v164 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v126, v157);
					v168 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v168, 1, v126, v158);
					v172 = add_r(v81, splat(144u32 as u32));
					v174 = add64(splat64(a2 as u64), cat_w(v172, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v172, 1, v126, cat_w(v163, R([vdupq_n_u32(0); 2])));
					v177 = add_r(v81, splat(4u32 as u32));
					v179 = add64(splat64(a2 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
					v180 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v177), 1);
					{ let i = words2(v177); stj_u32(v126, orr_r(v180, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 20);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					v184 = (fp as u64).wrapping_add(17920);
					v185 = (fp as u64).wrapping_add(33280);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(23552), v93, a0, v184.wrapping_sub(v185));
					break 'b19;
				} else {
					v189 = (fp as u64).wrapping_add(17920);
					v190 = (fp as u64).wrapping_add(33280);
					i617a369256cc3906(cx, fp.wrapping_add(23552), v93, v140, v189.wrapping_sub(v190));
					break 'b19;
				}
			}
			'b22: {
				v194 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 20);
				v195 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 20)) as *const u32).read_unaligned();
				v196 = ia2ce430d63810900(cx, fp.wrapping_add(23552), v93, a2, a5, 1u32, v81, v195, true);
				v197 = ceq_r(v196, R([vdupq_n_u32(0); 2]));
				v198 = v197;
				v199 = bic_r(v93, v198);
				v200 = any(&v199);
				if v200 {
					v202 = ia2ce430d63810900(cx, fp.wrapping_add(23552), v199, a2, a5, 1u32, v83, 0u32, false);
					v204 = bsl_r(v199, ceq_r(v202, R([vdupq_n_u32(0); 2])), v197);
					v207 = v204;
					break 'b22;
				} else {
					v207 = v197;
					break 'b22;
				}
			}
			'b25: {
				v208 = v207;
				v209 = bic_r(v93, v208);
				v210 = any(&v209);
				if v210 {
					v212 = ia2ce430d63810900(cx, fp.wrapping_add(23552), v209, a2, a5, 1u32, v85, 0u32, false);
					v214 = bsl_r(v209, ceq_r(v212, R([vdupq_n_u32(0); 2])), v207);
					v217 = v214;
					break 'b25;
				} else {
					v217 = v207;
					break 'b25;
				}
			}
			v218 = v217;
			v219 = and_r(v93, v218);
			v220 = orr_r(v92, v219);
			v221 = bic_r(v93, v220);
			v222 = any(&v221);
			if v222 {
				'b30: {
					v224 = lda_u64(v39, v221);
					v226 = lda_u32_o(add64(v224, splat64(12u64 as u64)), v221);
					v227 = cne_r(v226, splat(0u32 as u32));
					v228 = ceq_r(v227, R([vdupq_n_u32(0); 2]));
					v229 = v228;
					v230 = and_r(v221, v229);
					v231 = any(&v230);
					if v231 {
						v234 = (words2(v48)[first(&v230) & 7] as u32);
						v235 = i2a8494235adbf271(cx, fp.wrapping_add(23552), v230, a2, a5, 1u32, v81, v234);
						v237 = bsl_r(v230, ceq_r(v235, R([vdupq_n_u32(0); 2])), v228);
						v240 = v237;
						break 'b30;
					} else {
						v240 = v228;
						break 'b30;
					}
				}
				'b33: {
					v241 = v240;
					v242 = bic_r(v221, v241);
					v243 = any(&v242);
					if v243 {
						v245 = (words2(v49)[first(&v242) & 7] as u32);
						v246 = i2a8494235adbf271(cx, fp.wrapping_add(23552), v242, a2, a5, 1u32, v85, v245);
						v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
						v251 = v248;
						break 'b33;
					} else {
						v251 = v240;
						break 'b33;
					}
				}
				v252 = v251;
				v253 = and_r(v221, v252);
				v254 = orr_r(v220, v253);
				v255 = bic_r(v221, v254);
				v256 = any(&v255);
				if v256 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v264 = a2.wrapping_add(336u64);
						(((v264 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v267 = a2.wrapping_add(344u64);
						(((v267 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v270 = a2.wrapping_add(352u64);
						(((v270 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						if v256 {
							v275 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v275 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v256 {
									v286 = v275.wrapping_add(4u32);
									if v256 {
										if ((v286 < 432u32)) {
											v275 = v286;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v280 = v227;
						v281 = and_r(v255, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words2(v48)[first(&v281) & 7] as u32);
							v295 = ic039c738c980572f(cx, fp.wrapping_add(23552), v281, a0, a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v254, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 2])))[last(&v300)] as u64));
								v304 = v299;
								break 'b48;
							} else {
								v304 = v299;
								break 'b48;
							}
						} else {
							v304 = v254;
							break 'b48;
						}
					}
					v305 = bic_r(v255, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v305);
						v316 = i4226138c877007b4(cx, fp.wrapping_add(23552), v305, a5, a4, cat_w(v314, R([vdupq_n_u32(0); 2])));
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
		} else {
			return ;
		}
	}
}

/// `sk_estimate`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3fc053ab91f73da1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v8: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v69: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v75: R<4>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = ie52efee1930658ca(cx, fp.wrapping_add(2048), v36, cat_w(a1, R([vdupq_n_u32(0); 2])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, ({ let w0 = l64(v73); let w1 = l64(a0); let mut _o = [0u64; 8]; let mut _m = bits(&v37); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4004dea91d271855(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: u64) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v74: R<4>;
	let mut v76: u64;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v84: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v102: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v218: R<4>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v294: u32;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v272: R<2>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v29, v30, v31) = (v2, 0u32, v8);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = lda_u32(a2, v29);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = add64(a0, splat64(184u64 as u64));
				v42 = lda_u64(v41, v37);
				v43 = (l64(v42)[first(&v37) & 7] as u64);
				v44 = i883bfda559bbc8a0(cx, fp.wrapping_add(19968), v37, v43, a2, v30);
				v45 = i71ed6b5a8fea791d(cx, fp.wrapping_add(19968), v37, splat64(a1 as u64), a2, splat(v30 as u32));
				v46 = (words2(v44)[first(&v37) & 7] as u32);
				v47 = i10a0eb4c037b3f35(cx, fp.wrapping_add(19968), v37, a0, v46);
				v48 = add_r(v45, splat(0u32 as u32));
				{ let i = words2(v48); stj_u32(v37, v47, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v54, v55) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v56 = any(&v54);
						if v56 {
							v67 = clt_r(splat(v55 as u32), v47);
							v68 = and_r(v54, v67);
							v69 = any(&v68);
							if v69 {
								'b16: {
									v74 = add64(add64(splat64(a1 as u64), cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
									v76 = (2u32.wrapping_mul(v55) as u64);
									v77 = add64(v74, splat64(v76 as u64));
									v79 = ceq_r(v44, splat(4294967295u32 as u32));
									v80 = bic_r(v68, v79);
									v81 = any(&v80);
									if v81 {
										v84 = lda_u64(v41, v80);
										v91 = lda_u8(add64(v84, cat_w(add_r(add_r(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), splat(8u32 as u32)), splat(v55 as u32)), R([vdupq_n_u32(0); 2]))), v80);
										v93 = bsl_r(v80, v91, splat(v55 as u32));
										v96 = v93;
										break 'b16;
									} else {
										v96 = splat(v55 as u32);
										break 'b16;
									}
								}
								{ let i = words2(v45); stj_u16(v68, and_r(v96, splat(0xffff)), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64).wrapping_add((v76 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v99 = bic_r(v68, v31);
								v100 = any(&v99);
								if v100 {
									v102 = v55.wrapping_add(1u32);
									(v54, v55) = (v99, v102);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b19: {
						v58 = bic_r(v37, v31);
						v60 = lda_u32(add64(a2, splat64(4u64 as u64)), v58);
						v62 = cge_r(splat(v30 as u32), v60);
						v63 = and_r(v58, v62);
						v64 = any(&v63);
						if v64 {
							'b22: {
								v106 = ceq_r(v44, splat(4294967295u32 as u32));
								v107 = bic_r(v63, v106);
								v108 = any(&v107);
								if v108 {
									v117 = lda_u64(v41, v107);
									v122 = lda_u32(add64(v117, cat_w(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v107);
									v123 = bsl_r(v107, v122, splat(8u32 as u32));
									v126 = v123;
									break 'b22;
								} else {
									v126 = splat(8u32 as u32);
									break 'b22;
								}
							}
							'b30: {
								v129 = cne_r(and_r(v126, splat(2u32 as u32)), splat(0u32 as u32));
								v130 = and_r(v63, v129);
								v131 = bic_r(v63, v129);
								v132 = any(&v130);
								if v132 {
									v135 = lda_u32(add64(a2, splat64(24u64 as u64)), v130);
									v138 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v135, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
									v141 = v138;
									break 'b30;
								} else {
									v141 = splat(v13 as u32);
									break 'b30;
								}
							}
							v142 = bsl_r(v131, splat(0u32 as u32), v141);
							v145 = cne_r(and_r(v126, splat(4u32 as u32)), splat(0u32 as u32));
							v146 = and_r(v63, v145);
							v147 = bic_r(v63, v145);
							v148 = add64(a2, splat64(24u64 as u64));
							v149 = lda_u32(v148, v146);
							v150 = bsl_r(v147, splat(0u32 as u32), v149);
							v151 = lda_u32(v148, v63);
							v153 = ia5e097b803e80521(cx, fp.wrapping_add(19968), v63, a3, 1u32, mul_r(splat(4u32 as u32), v151), 8u32);
							v155 = ia5e097b803e80521(cx, fp.wrapping_add(19968), v63, a3, 1u32, mul_r(splat(8u32 as u32), v142), 8u32);
							v156 = ia5e097b803e80521(cx, fp.wrapping_add(19968), v63, a3, 1u32, v150, 8u32);
							v157 = ceq_r(v153, splat(4294967295u32 as u32));
							v159 = orr_r(v157, ceq_r(v155, splat(4294967295u32 as u32)));
							v162 = orr_r(v159, ceq_r(v156, splat(4294967295u32 as u32)));
							v163 = and_r(v63, v162);
							v164 = orr_r(v31, v163);
							v165 = bic_r(v63, v164);
							v166 = any(&v165);
							if v166 {
								v168 = add_r(v45, splat(4u32 as u32));
								{ let i = words2(v168); stj_u32(v165, splat(2u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v172 = add_r(v45, splat(40u32 as u32));
								v173 = lda_u32(v148, v165);
								ief9716c44b23a2d5(cx, fp.wrapping_add(19968), v165, a1, v172, v153, v173, 4u32);
								ief9716c44b23a2d5(cx, fp.wrapping_add(19968), v165, a1, add_r(v45, splat(56u32 as u32)), v155, v142, 8u32);
								ief9716c44b23a2d5(cx, fp.wrapping_add(19968), v165, a1, add_r(v45, splat(72u32 as u32)), v156, v150, 1u32);
								(v111, v112) = (v165, v164);
								break 'b19;
							} else {
								(v111, v112) = (v8, v164);
								break 'b19;
							}
						} else {
							(v111, v112) = (v8, v31);
							break 'b19;
						}
					}
					'b29: {
						v113 = bic_r(v58, v111);
						v114 = bic_r(v113, v112);
						v115 = any(&v114);
						if v115 {
							'b33: {
								v181 = ceq_r(v47, splat(1u32 as u32));
								v182 = v181;
								v183 = and_r(v114, v182);
								v184 = add64(a2, splat64(20u64 as u64));
								v185 = lda_u32(v184, v183);
								v186 = add_r(v185, splat(32u32 as u32));
								v189 = ld_u32(base_on(&v183, 0u64.wrapping_add((a1 as u64))), ix_on(v183, v186), 1);
								v191 = and_r(v181, ceq_r(v189, splat(1u32 as u32)));
								v192 = v191;
								v193 = and_r(v114, v192);
								v194 = any(&v193);
								if v194 {
									'b38: {
										v201 = lda_u32(v184, v193);
										v205 = ld_u16((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v193, v201), 1);
										v206 = v205;
										v208 = ceq_r(v44, splat(4294967295u32 as u32));
										v209 = bic_r(v193, v208);
										v210 = any(&v209);
										if v210 {
											v218 = lda_u64(v41, v209);
											v225 = lda_u8(add64(v218, cat_w(add_r(add_r(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), splat(8u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
											v227 = bsl_r(v209, v225, splat(0u32 as u32));
											v230 = v227;
											break 'b38;
										} else {
											v230 = splat(0u32 as u32);
											break 'b38;
										}
									}
									v232 = bsl_r(v193, ceq_r(v206, v230), v191);
									v213 = v232;
									break 'b33;
								} else {
									v213 = v191;
									break 'b33;
								}
							}
							'b41: {
								v214 = v213;
								v215 = and_r(v114, v214);
								v216 = any(&v215);
								if v216 {
									v234 = add_r(v45, splat(4u32 as u32));
									{ let i = words2(v234); stj_u32(v215, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v238 = orr_r(v111, v215);
									v241 = v238;
									break 'b41;
								} else {
									v241 = v111;
									break 'b41;
								}
							}
							v242 = bic_r(v114, v241);
							v243 = bic_r(v242, v112);
							v244 = any(&v243);
							if v244 {
								v246 = add64(a2, splat64(32u64 as u64));
								v247 = lda_u32(v246, v243);
								v250 = ia5e097b803e80521(cx, fp.wrapping_add(19968), v243, a3, 1u32, mul_r(splat(4u32 as u32), add_r(v247, splat(1u32 as u32))), 8u32);
								v251 = add64(a2, splat64(24u64 as u64));
								v252 = lda_u32(v251, v243);
								v254 = cgt_r(v252, splat(1u32 as u32));
								v255 = and_r(v243, v254);
								v256 = bic_r(v243, v254);
								v257 = lda_u32(v251, v255);
								v260 = ia5e097b803e80521(cx, fp.wrapping_add(19968), v243, a3, 1u32, mul_r(splat(8u32 as u32), bsl_r(v256, splat(1u32 as u32), v257)), 8u32);
								v261 = ceq_r(v250, splat(4294967295u32 as u32));
								v264 = orr_r(v261, ceq_r(v260, splat(4294967295u32 as u32)));
								v265 = and_r(v243, v264);
								v266 = orr_r(v112, v265);
								v267 = bic_r(v243, v241);
								v268 = bic_r(v267, v266);
								v269 = any(&v268);
								if v269 {
									v272 = add_r(v45, splat(24u32 as u32));
									v274 = add64(splat64(a1 as u64), cat_w(v272, R([vdupq_n_u32(0); 2])));
									v275 = lda_u32(v246, v268);
									{ let i = words2(v272); stj_u64(v268, cat_w(sub_r(v275, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v279 = add_r(v45, splat(32u32 as u32));
									v280 = lda_u32(v246, v268);
									ief9716c44b23a2d5(cx, fp.wrapping_add(19968), v268, a1, v279, v250, add_r(v280, splat(1u32 as u32)), 4u32);
									v283 = add_r(v45, splat(40u32 as u32));
									v284 = lda_u32(v251, v268);
									ief9716c44b23a2d5(cx, fp.wrapping_add(19968), v268, a1, v283, v260, v284, 4u32);
									v286 = add_r(v45, splat(48u32 as u32));
									v287 = lda_u32(v251, v268);
									v289 = add_r(v260, mul_r(splat(4u32 as u32), v287));
									v290 = lda_u32(v251, v268);
									ief9716c44b23a2d5(cx, fp.wrapping_add(19968), v268, a1, v286, v289, v290, 4u32);
									v197 = v266;
									break 'b29;
								} else {
									v197 = v266;
									break 'b29;
								}
							} else {
								v197 = v112;
								break 'b29;
							}
						} else {
							v197 = v112;
							break 'b29;
						}
					}
					v198 = bic_r(v37, v197);
					v199 = any(&v198);
					if v199 {
						v294 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v198, v294, v197);
						continue 'l1;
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

/// `cache_index_room`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i401a0d03905d7477(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40492c260c346dfa(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v7, v61);
	v63 = bic_r(v7, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v63, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v63, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v63, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v63, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								i3e5a1de908f58da4(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v85);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(43776);
								v161 = (fp as u64).wrapping_add(49664);
								i8b1c1eabb9d53f55(cx, fp.wrapping_add(46592), v116, v158, v159, v160.wrapping_sub(v161));
								v165 = (((v160.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v166 = bsl_r(v116, splat(v165 as u32), v86);
								v167 = (((v156 as u64)) as *const u32).read_unaligned();
								v168 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v116, v147, v167);
								v169 = v165;
								(v172, v173, v174) = (v169, v155, v166);
								break 'b25;
							} else {
								(v172, v173, v174) = (v45, v85, v86);
								break 'b25;
							}
						}
						v176 = (words2(bsl_r(v138, splat(0u32 as u32), splat(v172 as u32)))[first(&v63) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v63, v93, v176);
						if v64 {
							v179 = v84.wrapping_add(1u32);
							if v64 {
								if ((v179 < v48)) {
									(v84, v85, v86) = (v179, v173, v174);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

