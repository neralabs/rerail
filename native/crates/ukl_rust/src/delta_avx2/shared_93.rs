//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7951df812d19641(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7c56ce71de453b3(cx: Cx) {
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
	i5b46a89b9d0fcaec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie817c06355020cf6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	v3 = k;
	v10 = (cx.fp as u64 + 1536);
	(((v10 as u64)) as *mut u64).write_unaligned(a0);
	v12 = (cx.fp as u64 + 1544);
	(((v12 as u64)) as *mut u64).write_unaligned(a1);
	v14 = (cx.fp as u64 + 1552);
	(((v14 as u64)) as *mut u64).write_unaligned(a2);
	v16 = (cx.fp as u64 + 1560);
	(((v16 as u64)) as *mut u32).write_unaligned(a3);
	v18 = (cx.fp as u64 + 1564);
	(((v18 as u64)) as *mut u32).write_unaligned(a4);
	v20 = (cx.fp as u64 + 1568);
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	(((v20 as u64)) as *mut u32).write_unaligned(v22);
	v24 = (cx.fp as u64 + 1572);
	v26 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	(((v24 as u64)) as *mut u32).write_unaligned(v26);
	v28 = (cx.fp as u64 + 1576);
	v30 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	(((v28 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64 + 1580);
	(((v32 as u64)) as *mut u32).write_unaligned(a5);
	v34 = (cx.fp as u64 + 3072);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v34 as u64) as *mut u8, 48); }
	return ;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8421ca5a128186b(cx: Cx) {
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
	if48f53d8ac311c45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie85e5d53359ac8e5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ie757630af68024f1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i433cc414b2276996(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie863e6e21a87a079(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	'b3: {
		v2 = k;
		v14 = fla(cx.fp as u64 + 7424, 208);
		v15 = fla(cx.fp as u64 + 14080, 208);
		i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v17 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v20 = fla(cx.fp as u64 + 20736, 64);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v22);
		v24 = fla(cx.fp as u64 + 7628, 208);
		v25 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v26 = fla(cx.fp as u64 + 22784, 64);
		v28 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v23 as u64), v25);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23, v25);
			v37 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v41 = (((v21 as u64)) as *const u32).read_unaligned();
		v42 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v41);
		v43 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(8u64 as u64)), v2);
		v49 = cne_r(v47, splat(0u32 as u32));
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			'b9: {
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v50, 64);
				v54 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v56 = lda_u32(add64(v54, splat64(0u64 as u64)), v50);
				v57 = fla(cx.fp as u64 + 25088, 216);
				v58 = (l64(v14)[first(&v50)] as u64);
				v60 = eq64(v14, splat64(v58 as u64));
				v61 = bic_r(v50, v60);
				v62 = any(&v61);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v14);
					v68 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v50, 216);
					break 'b9;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v58);
					v72 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v50, 216);
					break 'b9;
				}
			}
			'b12: {
				v75 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v76 = fla(cx.fp as u64 + 32000, 216);
				if v62 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v14);
					v79 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v50, 216);
					break 'b12;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v58);
					v83 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v50, 216);
					break 'b12;
				}
			}
			v87 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v88 = add_r(v75, v87);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v50, 64);
			v90 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v92 = lda_u32(add64(v90, splat64(4u64 as u64)), v50);
			v93 = mul_r(v88, v92);
			v95 = cgt_r(v56, v93);
			v96 = bic_r(v50, v95);
			v97 = bsl_r(v96, v93, v56);
			v98 = fla(cx.fp as u64 + 7608, 208);
			v99 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v100 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v50, v99);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v50, 64);
			v102 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v104 = lda_u32(add64(v102, splat64(4u64 as u64)), v50);
			v107 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v104, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v109, v110) = (v50, splat(1u32 as u32));
			'l13: loop {
				'b18: {
					v111 = any(&v109);
					if v111 {
						v121 = clt_r(v110, v107);
						v122 = and_r(v109, v121);
						v123 = any(&v122);
						if v123 {
							v127 = bsl_r(v122, mul_r(v110, splat(2u32 as u32)), v110);
							(v109, v110) = (v122, v127);
							continue 'l13;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v113 = mul_r(v100, v110);
				v115 = cgt_r(v97, v113);
				v116 = bic_r(v50, v115);
				v118 = bsl_r(v50, bsl_r(v116, v113, v97), splat(0u32 as u32));
				v65 = v118;
				break 'b8;
			}
		} else {
			v65 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v65;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8703937aeefbd23(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v172: R<1>;
	let mut v177: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v231: R<1>;
	v7 = k;
	v37 = 0u32;
	v52 = (l64(a3)[first(&v7)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v7, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 38912);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v7, v66);
		v68 = bic_r(v7, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words1(v64)[first(&v68)] as u32);
				v74 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v87 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v68, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v68, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v68);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v68);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v68, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v68, v120);
			v122 = orr_r(v67, v121);
			v123 = bic_r(v68, v122);
			v124 = any(&v123);
			if v124 {
				v127 = lda_u32(add64(v81, splat64(4u64 as u64)), v123);
				v128 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v123, v58, v127);
				(v131, v132, v133, v134, v135, v136) = (v123, splat(0u32 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v137 = any(&v131);
						if v137 {
							v142 = lda_u32(add64(v128, splat64(320u64 as u64)), v131);
							v143 = bsl_r(v131, v142, v133);
							v145 = clt_r(v132, v143);
							v146 = and_r(v131, v145);
							v147 = any(&v146);
							if v147 {
								v151 = lda_u32(add64(v128, splat64(324u64 as u64)), v146);
								v152 = bsl_r(v146, v151, v134);
								v157 = bsl_r(v146, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v152, v132), splat(3u32 as u32)))), v135);
								v160 = lda_u32(add64(v128, cat_w(v157, R([vdupq_n_u32(0); 1]))), v146);
								v163 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
								v164 = and_r(v146, v163);
								v166 = bsl_r(v164, add_r(v136, splat(1u32 as u32)), v136);
								v167 = bic_r(v146, v122);
								v168 = any(&v167);
								if v168 {
									v172 = bsl_r(v167, add_r(v132, splat(1u32 as u32)), v132);
									(v131, v132, v133, v134, v135, v136) = (v167, v172, v143, v152, v157, v166);
									continue 'l10;
								} else {
									v139 = v166;
									break 'b15;
								}
							} else {
								v139 = v136;
								break 'b15;
							}
						} else {
							v139 = v136;
							break 'b15;
						}
					}
					(v175, v176) = (v123, splat(16u32 as u32));
					'l18: loop {
						'b23: {
							v177 = any(&v175);
							if v177 {
								v193 = clt_r(v176, mul_r(splat(2u32 as u32), v139));
								v194 = and_r(v175, v193);
								v195 = any(&v194);
								if v195 {
									v199 = bsl_r(v194, mul_r(v176, splat(2u32 as u32)), v176);
									v200 = bic_r(v194, v122);
									(v175, v176) = (v200, v199);
									continue 'l18;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v181 = cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v176)), R([vdupq_n_u32(0); 1]));
						v182 = (l64(v91)[first(&v123)] as u64);
						v183 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v123, v182, 4u32, v181);
						v185 = ceq_r(v183, R([vdupq_n_u32(0); 1]));
						v186 = and_r(v123, v185);
						v187 = orr_r(v122, v186);
						v188 = bic_r(v123, v187);
						v189 = any(&v188);
						if v189 {
							v204 = lda_u32(add64(v81, splat64(16u64 as u64)), v188);
							v205 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v188, v58, v204);
							sta_u32(add64(v205, splat64(320u64 as u64)), v188, v176);
							(v210, v211) = (v188, splat(0u32 as u32));
							'l26: loop {
								v212 = any(&v210);
								if v212 {
									v216 = clt_r(v211, mul_r(splat(4u32 as u32), v176));
									v217 = and_r(v210, v216);
									v218 = any(&v217);
									if v218 {
										sta_u32(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v211)), R([vdupq_n_u32(0); 1]))), v217, splat(0u32 as u32));
										v226 = bic_r(v217, v187);
										v227 = any(&v226);
										if v227 {
											v231 = bsl_r(v226, add_r(v211, splat(1u32 as u32)), v211);
											(v210, v211) = (v226, v231);
											continue 'l26;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia6b3076bb337506d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8f2ba6bcec6733b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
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
		v22 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v21, a4);
		v23 = (a5 == 6u32);
		if v23 {
			v29 = splat(if v23 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v26 = i40409016b43e81e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v22);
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
			v42 = i2517d294bafcf67e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, a1, v41);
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

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie92cf759230b9f58(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a3)[first(&v4)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v38 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v4);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v4);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v4, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = i43ad1967d3bca6fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, v19, a4, a5);
			v34 = splat(v32 as u32);
			break 'b5;
		}
	}
	return v34;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie936e61b750873fd(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: u64;
	let mut v29: u64;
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
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v38: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v162: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v164: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v165: R<1>;
	let mut v119: bool;
	let mut v132: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v196: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v129: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v283: bool;
	let mut v298: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = ceq_r(a5, splat(4294967295u32 as u32));
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v33, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v49 = any(&v40);
					if v49 {
						v57 = add_r(a1, splat(8u32 as u32));
						v60 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v40, v57), 1);
						v61 = bsl_r(v40, v60, v42);
						v62 = clt_r(v41, v61);
						v65 = and_r(v62, clt_r(v43, splat(2u32 as u32)));
						v66 = and_r(v40, v65);
						v67 = any(&v66);
						if v67 {
							'b14: {
								v70 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v66, v29, a2, v41);
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v66, v72);
								v74 = any(&v73);
								if v74 {
									v81 = bsl_r(v73, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v41)))), v44);
									v84 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v73, v81), 1);
									v86 = bsl_r(v73, cne_r(v84, splat(1u32 as u32)), v71);
									(v89, v90) = (v86, v81);
									break 'b14;
								} else {
									(v89, v90) = (v71, v44);
									break 'b14;
								}
							}
							'b22: {
								v91 = v89;
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v92);
								v94 = bic_r(v93, v32);
								v95 = any(&v94);
								if v95 {
									'b26: {
										v98 = ceq_r(v43, splat(0u32 as u32));
										v99 = and_r(v94, v98);
										v100 = bic_r(v94, v98);
										v101 = any(&v99);
										if v101 {
											v112 = bsl_r(v99, v70, v45);
											v113 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, v29, a2, a3, a4, v41);
											v114 = bsl_w(v99, v113, v46);
											(v117, v118) = (v112, v114);
											break 'b26;
										} else {
											(v117, v118) = (v45, v46);
											break 'b26;
										}
									}
									'b35: {
										v119 = any(&v100);
										if v119 {
											v121 = bsl_r(v100, v70, v47);
											v122 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v29, a2, a3, a4, v41);
											v123 = bsl_w(v100, v122, v48);
											(v126, v127) = (v121, v123);
											break 'b35;
										} else {
											(v126, v127) = (v47, v48);
											break 'b35;
										}
									}
									v129 = bsl_r(v94, add_r(v43, splat(1u32 as u32)), v43);
									(v104, v105, v106, v107, v108) = (v129, v117, v118, v126, v127);
									break 'b22;
								} else {
									(v104, v105, v106, v107, v108) = (v43, v45, v46, v47, v48);
									break 'b22;
								}
							}
							v109 = bic_r(v66, v32);
							v110 = any(&v109);
							if v110 {
								v132 = bsl_r(v109, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46, v47, v48) = (v109, v132, v61, v104, v90, v105, v106, v107, v108);
								continue 'l3;
							} else {
								(v51, v52, v53, v54, v55) = (v104, v105, v107, v106, v108);
								break 'b9;
							}
						} else {
							(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
							break 'b9;
						}
					} else {
						(v51, v52, v53, v54, v55) = (v43, v45, v47, v46, v48);
						break 'b9;
					}
				}
				if v34 {
					v135 = fla(cx.fp as u64 + 10752, 352);
					v136 = fla(cx.fp as u64 + 22016, 352);
					icfc16f0299d08995(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, a0, a5);
					v138 = fla(cx.fp as u64 + 52736, 352);
					cpy(at((cx.fp as u64 + 22016), iota(0), 352), at((cx.fp as u64 + 52736), iota(0), 352), &v33, 352);
					cpy(at((cx.fp as u64 + 10752), iota(0), 352), at((cx.fp as u64 + 22016), iota(0), 352), &v33, 352);
					v141 = fla(cx.fp as u64 + 11052, 352);
					{ let i = words1(iota(0)); stj_u32(v33, v51, |j| (((cx.fp as u64 + 11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 11032, 352);
					v144 = cat_w(v52, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v33, orr_r(v144, shl64(cat_w(v53, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v149 = fla(cx.fp as u64 + 11016, 352);
					{ let i = words1(iota(0)); stj_u64(v33, v54, |j| (((cx.fp as u64 + 11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v151 = fla(cx.fp as u64 + 11024, 352);
					{ let i = words1(iota(0)); stj_u64(v33, v55, |j| (((cx.fp as u64 + 11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v153 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v33, v135);
					(v156, v157, v158, v159, v160, v161) = (v33, v153, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v162 = any(&v156);
							if v162 {
								v168 = cne_r(v157, splat(4294967295u32 as u32));
								v169 = and_r(v156, v168);
								v170 = any(&v169);
								if v170 {
									'b34: {
										v174 = cge_r(v157, v158);
										v175 = and_r(v169, v174);
										v176 = bic_r(v169, v175);
										v177 = bic_r(v176, v32);
										v178 = any(&v177);
										if v178 {
											(v190, v191, v192, v193, v194, v195) = (v177, splat(0u32 as u32), v159, splat(if true { u32::MAX } else { 0 }), v160, v161);
											'l33: loop {
												'b42: {
													v196 = any(&v190);
													if v196 {
														v206 = add_r(a1, splat(8u32 as u32));
														v209 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v190, v206), 1);
														v210 = bsl_r(v190, v209, v192);
														v213 = and_r(clt_r(v191, v210), v193);
														v214 = and_r(v190, v213);
														v215 = any(&v214);
														if v215 {
															'b45: {
																v222 = bsl_r(v214, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v191)))), v194);
																v225 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v214, v222), 1);
																v227 = ceq_r(v225, splat(3u32 as u32));
																v228 = and_r(v214, v227);
																v229 = bic_r(v214, v227);
																v230 = any(&v228);
																if v230 {
																	v233 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v228, a0, v29, a2, a5, v157, v191);
																	v234 = add_r(v222, splat(4u32 as u32));
																	v237 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v228, v234), 1);
																	v240 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v228, a0, v29, a2, a5, v157, and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v242 = bsl_r(v228, eq64(v233, v240), v193);
																	v245 = v242;
																	break 'b45;
																} else {
																	v245 = v193;
																	break 'b45;
																}
															}
															'b50: {
																v246 = any(&v229);
																if v246 {
																	'b51: {
																		v248 = ceq_r(v225, splat(4u32 as u32));
																		v251 = orr_r(v248, ceq_r(v225, splat(5u32 as u32)));
																		v252 = and_r(v229, v251);
																		v253 = bic_r(v229, v251);
																		v254 = any(&v252);
																		if v254 {
																			v262 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v29, a2, a5, v157, v191);
																			v263 = add_r(v222, splat(8u32 as u32));
																			v266 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v252, v263), 1);
																			v267 = cat_w(v266, R([vdupq_n_u32(0); 1]));
																			v268 = add_r(v222, splat(12u32 as u32));
																			v271 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v252, v268), 1);
																			v276 = bsl_w(v252, orr_r(v267, shl64(cat_w(v271, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v195);
																			v278 = bsl_r(v252, eq64(v262, v276), v245);
																			(v281, v282) = (v278, v276);
																			break 'b51;
																		} else {
																			(v281, v282) = (v245, v195);
																			break 'b51;
																		}
																	}
																	v283 = any(&v253);
																	if v283 {
																		v286 = ceq_r(v225, splat(1u32 as u32));
																		v287 = and_r(v253, v286);
																		v288 = any(&v287);
																		if v288 {
																			v291 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v287, a0, v29, a2, a5, v157, v191);
																			v292 = i7cf125c27fd56b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v287, a0, v29, a2, a3, a4, v191);
																			v294 = bsl_r(v287, eq64(v291, v292), v281);
																			(v257, v258) = (v294, v282);
																			break 'b50;
																		} else {
																			(v257, v258) = (v281, v282);
																			break 'b50;
																		}
																	} else {
																		(v257, v258) = (v281, v282);
																		break 'b50;
																	}
																} else {
																	(v257, v258) = (v245, v195);
																	break 'b50;
																}
															}
															v259 = bic_r(v214, v32);
															v260 = any(&v259);
															if v260 {
																v298 = bsl_r(v259, add_r(v191, splat(1u32 as u32)), v191);
																(v190, v191, v192, v193, v194, v195) = (v259, v298, v210, v257, v222, v258);
																continue 'l33;
															} else {
																(v198, v199, v200, v201) = (v257, v210, v222, v258);
																break 'b42;
															}
														} else {
															(v198, v199, v200, v201) = (v193, v210, v194, v195);
															break 'b42;
														}
													} else {
														(v198, v199, v200, v201) = (v193, v192, v194, v195);
														break 'b42;
													}
												}
												v202 = v198;
												v203 = and_r(v177, v202);
												v204 = bsl_r(v203, v157, v158);
												(v183, v184, v185, v186) = (v204, v199, v200, v201);
												break 'b34;
											}
										} else {
											(v183, v184, v185, v186) = (v158, v159, v160, v161);
											break 'b34;
										}
									}
									v187 = bic_r(v169, v32);
									v188 = any(&v187);
									if v188 {
										v301 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v187, v135);
										v302 = bsl_r(v187, v301, v157);
										(v156, v157, v158, v159, v160, v161) = (v187, v302, v183, v184, v185, v186);
										continue 'l15;
									} else {
										v164 = v183;
										break 'b25;
									}
								} else {
									v164 = v158;
									break 'b25;
								}
							} else {
								v164 = v158;
								break 'b25;
							}
						}
						v165 = bsl_r(v33, v164, splat(4294967295u32 as u32));
						v38 = v165;
						break 'b4;
					}
				} else {
					v38 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie958beb425fb9303(cx: Cx) {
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
	i795caee03315fc1d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie980564791373f69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9919f3602f11460(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words1(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9abac4f9a0e8bbf(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v126: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v13 = 0i64;
		v14 = fla(cx.fp as u64 + 7424, 80);
		v16 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v17 = fla(cx.fp as u64 + 9984, 80);
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v16);
			v25 = fla(cx.fp as u64 + 27136, 80);
			cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 27136), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v18, v16);
			v29 = fla(cx.fp as u64 + 27136, 80);
			cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 27136), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 9984), iota(0), 80), &v2, 80);
	(v34, v35, v36, v37, v38, v39, v40) = (v2, a1, splat(0u32 as u32), splat(v10 as u32), splat64(v13 as u64), splat(v10 as u32), v8);
	'l4: loop {
		'b9: {
			v41 = fla(cx.fp as u64 + 7472, 80);
			v42 = ld_u32(((cx.fp as u64 + 7472)) as *const u8, iota(0), 80);
			v43 = fla(cx.fp as u64 + 7468, 80);
			v44 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
			v45 = sub_r(v42, v44);
			v46 = i7cef173fa23c53a4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v34, v14);
			v47 = add_r(v45, v46);
			v48 = clt_r(v35, v47);
			v49 = v48;
			v50 = bic_r(v34, v49);
			v51 = add_r(v36, splat(1u32 as u32));
			v53 = lda_u32(add64(a0, splat64(196u64 as u64)), v50);
			v56 = orr_r(v48, ceq_r(v51, v53));
			v57 = and_r(v34, v56);
			v58 = any(&v57);
			if v58 {
				'b10: {
					sta_u8(a3, v57, and_r(cge_r(v35, v45), splat(1)));
					v62 = cne_r(lda_u8(a3, v57), R([vdupq_n_u32(0); 1]));
					v63 = v62;
					v64 = and_r(v57, v63);
					v65 = bic_r(v57, v63);
					v66 = any(&v64);
					if v66 {
						v76 = fla(cx.fp as u64 + 7440, 80);
						v77 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v78 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v80 = lda_u32(add64(v78, splat64(8u64 as u64)), v64);
						v81 = bsl_r(v64, v80, v37);
						v84 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v64, v77, 0u32, sub_r(add_r(v81, v35), v45), splat(1u32 as u32), 0u64);
						v86 = bsl_w(v64, v84, v38);
						v88 = bsl_r(v64, (lo::<1, 2>(v86)), v39);
						(v91, v92, v93) = (v88, v81, v86);
						break 'b10;
					} else {
						(v91, v92, v93) = (v39, v37, v38);
						break 'b10;
					}
				}
				v94 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
				v96 = bsl_r(v65, add_r(v94, v35), v91);
				sta_u32(a2, v57, v96);
				v98 = fla(cx.fp as u64 + 15872, 80);
				cpy(at((cx.fp as u64 + 15872), iota(0), 80), at((cx.fp as u64 + 7424), iota(0), 80), &v57, 80);
				v100 = orr_r(v40, v57);
				(v69, v70, v71, v72) = (v100, v92, v93, v96);
				break 'b9;
			} else {
				(v69, v70, v71, v72) = (v40, v37, v38, v39);
				break 'b9;
			}
		}
		'b15: {
			v73 = bic_r(v34, v69);
			v74 = any(&v73);
			if v74 {
				'b16: {
					v103 = bsl_r(v73, sub_r(v35, v47), v35);
					v104 = fla(cx.fp as u64 + 7476, 80);
					v105 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
					v106 = fla(cx.fp as u64 + 13312, 80);
					v107 = (l64(a0)[first(&v73)] as u64);
					v109 = eq64(a0, splat64(v107 as u64));
					v110 = bic_r(v73, v109);
					v111 = any(&v110);
					if v111 {
						ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a0, v105);
						v117 = fla(cx.fp as u64 + 27136, 80);
						cpy(at((cx.fp as u64 + 13312), iota(0), 80), at((cx.fp as u64 + 27136), iota(0), 80), &v73, 80);
						break 'b16;
					} else {
						i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, v107, v105);
						v121 = fla(cx.fp as u64 + 27136, 80);
						cpy(at((cx.fp as u64 + 13312), iota(0), 80), at((cx.fp as u64 + 27136), iota(0), 80), &v73, 80);
						break 'b16;
					}
				}
				cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 13312), iota(0), 80), &v73, 80);
				v114 = v103;
				break 'b15;
			} else {
				v114 = v35;
				break 'b15;
			}
		}
		if v74 {
			v126 = bsl_r(v73, v51, v36);
			if v74 {
				(v34, v35, v36, v37, v38, v39, v40) = (v73, v114, v126, v70, v71, v72, v69);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_length`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b3587d199a8256(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i0af69fe33fbb62a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i82707bd2c1e110d0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e45b81ee8673c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f0b1a5b7a005f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0e7a8c4c9ef9748e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea442454eaee5492(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea7b8f6d8f547539(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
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
	let mut v132: u32;
	let mut v134: u32;
	let mut v139: u32;
	let mut v140: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v156: bool;
	let mut v167: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v244: bool;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v246: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v216: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v217: bool;
	let mut v261: bool;
	let mut v362: u64;
	let mut v363: u64;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v263: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v235: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v316: bool;
	let mut v310: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v359: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	v10 = k;
	v40 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 40448);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v10, v99);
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
		v110 = and_r(v10, v109);
		v111 = bic_r(v10, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v111, v64, v127);
				v130 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				if ((v132 == 4u32)) {
					v139 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
					v140 = (v139 == 0u32);
					v141 = splat(if v140 { u32::MAX } else { 0 });
					v142 = bic_r(v111, v141);
					v144 = (((base_on(&v142, (v128.wrapping_add(356u64) as u64)) as u64)) as *const u32).read_unaligned();
					v147 = splat(if ((v140 | ((v144 != 0u32)))) { u32::MAX } else { 0 });
					v148 = and_r(v111, v147);
					v149 = orr_r(v110, v148);
					v150 = bic_r(v111, v149);
					v151 = any(&v150);
					if v151 {
						v159 = (((v128.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v128.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
						(v164, v165, v166) = (v150, splat(0u32 as u32), splat(v40 as u32));
						'l16: loop {
							v167 = any(&v164);
							if v167 {
								v170 = clt_r(v165, splat(v134 as u32));
								v171 = and_r(v164, v170);
								v172 = any(&v171);
								if v172 {
									'b31: {
										v175 = mul_r(splat(8u32 as u32), v165);
										v178 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(5u32 as u32))));
										v180 = add64(splat64(v128 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
										v181 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v171, v178), 1);
										v184 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(2u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v171, v184), 1);
										v188 = cne_r(v187, splat(0u32 as u32));
										v189 = (v159 == 1u32);
										v191 = and_r(splat(if v189 { u32::MAX } else { 0 }), ceq_r(v181, splat(1u32 as u32)));
										v192 = v191;
										v193 = and_r(v171, v192);
										v196 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(4u32 as u32))));
										v199 = ld_u32(base_on(&v193, 0u64.wrapping_add((v128 as u64))), ix_on(v193, v196), 1);
										v202 = and_r(v191, ceq_r(v199, splat(v161 as u32)));
										v203 = and_r(v171, v202);
										v204 = bic_r(v171, v202);
										v205 = any(&v203);
										if v205 {
											v208 = v188;
											v209 = and_r(v203, v208);
											v210 = bic_r(v203, v208);
											v212 = bsl_r(v210, splat(5u32 as u32), bsl_r(v209, splat(2u32 as u32), v166));
											{ let i = words1(v178); stj_u32(v203, v212, |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v216 = v212;
											break 'b31;
										} else {
											v216 = v166;
											break 'b31;
										}
									}
									'b41: {
										v217 = any(&v204);
										if v217 {
											v219 = (v159 == 2u32);
											v223 = and_r(and_r(splat(if v219 { u32::MAX } else { 0 }), ceq_r(v181, splat(3u32 as u32))), v188);
											v224 = and_r(v204, v223);
											v225 = any(&v224);
											if v225 {
												{ let i = words1(v178); stj_u32(v224, splat(6u32 as u32), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b41;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									}
									v228 = bic_r(v171, v149);
									v229 = any(&v228);
									if v229 {
										v235 = bsl_r(v228, add_r(v165, splat(1u32 as u32)), v165);
										(v164, v165, v166) = (v228, v235, v216);
										continue 'l16;
									} else {
										(v154, v155) = (v150, v149);
										break 'b15;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b15;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b15;
							}
						}
					} else {
						(v154, v155) = (v150, v149);
						break 'b15;
					}
				} else {
					(v154, v155) = (v111, v110);
					break 'b15;
				}
			}
			v156 = any(&v154);
			if v156 {
				(v240, v241, v242, v243) = (v154, splat(0u32 as u32), splat(v40 as u32), splat64(0u64 as u64));
				'l21: loop {
					'b30: {
						v244 = any(&v240);
						if v244 {
							v251 = clt_r(v241, splat(8u32 as u32));
							v252 = and_r(v240, v251);
							v253 = any(&v252);
							if v253 {
								(v258, v259, v260) = (v252, splat(0u32 as u32), splat(0u32 as u32));
								'l32: loop {
									'b44: {
										v261 = any(&v258);
										if v261 {
											v273 = clt_r(v259, splat(v134 as u32));
											v274 = and_r(v258, v273);
											v275 = any(&v274);
											if v275 {
												v278 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v274, splat64(v125 as u64), splat64(v128 as u64), v259, v130, v132);
												v280 = ceq_r(v278, v241);
												v281 = and_r(v274, v280);
												v283 = bsl_r(v281, add_r(v260, splat(1u32 as u32)), v260);
												v284 = bic_r(v274, v155);
												v285 = any(&v284);
												if v285 {
													v289 = bsl_r(v284, add_r(v259, splat(1u32 as u32)), v259);
													(v258, v259, v260) = (v284, v289, v283);
													continue 'l32;
												} else {
													v263 = v283;
													break 'b44;
												}
											} else {
												v263 = v260;
												break 'b44;
											}
										} else {
											v263 = v260;
											break 'b44;
										}
									}
									'b52: {
										v264 = bic_r(v252, v155);
										v266 = ceq_r(v263, splat(0u32 as u32));
										v267 = and_r(v264, v266);
										v268 = bic_r(v264, v267);
										v269 = bic_r(v268, v155);
										v270 = any(&v269);
										if v270 {
											v292 = add_r(splat(2u32 as u32), v241);
											v296 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v269, v292), 4);
											v297 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v269, v64, v296);
											v298 = (words1(v263)[first(&v269)] as u32);
											v299 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v269, v297, v298);
											v301 = ceq_r(v299, splat(4294967295u32 as u32));
											v302 = and_r(v269, v301);
											v303 = bic_r(v269, v301);
											v305 = bsl_r(v303, v299, bsl_r(v302, splat(268435455u32 as u32), v242));
											(v312, v313, v314, v315) = (v269, splat(0u32 as u32), v305, v243);
											'l51: loop {
												v316 = any(&v312);
												if v316 {
													v319 = clt_r(v313, splat(v134 as u32));
													v320 = and_r(v312, v319);
													v321 = any(&v320);
													if v321 {
														'b61: {
															v324 = i5432588f837b9258(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v320, splat64(v125 as u64), splat64(v128 as u64), v313, v130, v132);
															v326 = cne_r(v324, v241);
															v327 = and_r(v320, v326);
															v328 = bic_r(v320, v327);
															v329 = bic_r(v328, v155);
															v330 = any(&v329);
															if v330 {
																v336 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v313), splat(3u32 as u32))));
																{ let i = words1(v336); stj_u32(v329, v314, |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v341 = cne_r(v314, splat(268435455u32 as u32));
																v342 = and_r(v329, v341);
																v344 = bsl_r(v342, add_r(v314, splat(1u32 as u32)), v314);
																v346 = bsl_w(v342, add64(v315, splat64(1u64 as u64)), v315);
																(v349, v350) = (v344, v346);
																break 'b61;
															} else {
																(v349, v350) = (v314, v315);
																break 'b61;
															}
														}
														v351 = bic_r(v320, v155);
														v352 = any(&v351);
														if v352 {
															v355 = bsl_r(v351, add_r(v313, splat(1u32 as u32)), v313);
															(v312, v313, v314, v315) = (v351, v355, v349, v350);
															continue 'l51;
														} else {
															(v308, v309) = (v305, v350);
															break 'b52;
														}
													} else {
														(v308, v309) = (v305, v315);
														break 'b52;
													}
												} else {
													(v308, v309) = (v305, v315);
													break 'b52;
												}
											}
										} else {
											(v308, v309) = (v242, v243);
											break 'b52;
										}
									}
									v310 = any(&v264);
									if v310 {
										v359 = bsl_r(v264, add_r(v241, splat(1u32 as u32)), v241);
										(v240, v241, v242, v243) = (v264, v359, v308, v309);
										continue 'l21;
									} else {
										v246 = v309;
										break 'b30;
									}
								}
							} else {
								v246 = v243;
								break 'b30;
							}
						} else {
							v246 = v243;
							break 'b30;
						}
					}
					v247 = bic_r(v154, v155);
					v248 = any(&v247);
					if v248 {
						v362 = v128.wrapping_add(344u64);
						v363 = (((v362 as u64)) as *const u64).read_unaligned();
						(((v362 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v363 as u64), v246))[last(&v247)] as u64));
						return ;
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

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieab08846301a21a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i97ce041104eda360(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieab50406f667a70b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3d9c6cdbf862f405(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb01d77b9689cbde(cx: Cx) {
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
	i5722ed03d466b795(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

