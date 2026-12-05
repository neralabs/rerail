//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `layer_part_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92ace34d4d116e83(cx: Cx, k: R<2>, a0: u64, a1: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = i0cef4f17f618b1fd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla((cx.fp as u64).wrapping_add(3584), 8);
						cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = i397b1db4d8437467(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words2(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<2, 4>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = i397b1db4d8437467(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words2(iota(0)); stj_u32(v50, add_r(v58, (lo::<2, 4>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla((cx.fp as u64).wrapping_add(3584), 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92ee12d0998585ea(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i91e295acdd6f307c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9360ba98e973c423(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = i31b08881b6f0db7c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93a47f4c971db991(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93f78443e7183091(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((cx.fp as u64).wrapping_add(39168), 288);
			ifa7c731a43dc70a0(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v48, a0, a1, a4, a6, a7, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v53 = fla((cx.fp as u64).wrapping_add(77312), 288);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(77312), &v48, 288);
			v55 = fla((cx.fp as u64).wrapping_add(48640), 288);
			cpyb((cx.fp as u64).wrapping_add(48640), (cx.fp as u64).wrapping_add(39168), &v48, 288);
			v57 = fla((cx.fp as u64).wrapping_add(9472), 288);
			cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(48640), &v48, 288);
			v63 = i4d358d9ef767dda4(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v48, v57, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v66, v67) = (v48, v63);
			break 'b3;
		} else {
			(v66, v67) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v68 = bic_r(v2, v66);
		v69 = any(&v68);
		if v69 {
			v71 = (((v26 as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a7), splat(1u32 as u32))));
			v78 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v68, v75), 1);
			v79 = fla((cx.fp as u64).wrapping_add(18944), 176);
			v80 = fla((cx.fp as u64).wrapping_add(24576), 176);
			iaa298b69769a319c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v68, splat64(a0 as u64), a2, v78, a3, v25);
			v82 = fla((cx.fp as u64).wrapping_add(48640), 176);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(48640), &v68, 176);
			cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(24576), &v68, 176);
			v88 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v78), splat(0u32 as u32))));
			v91 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v68, v88), 1);
			v92 = v91;
			v97 = i44177c7a1af80c1c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v68, splat64(a1 as u64), v79, v92, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v98 = bsl_w(v68, v97, v67);
			v101 = v98;
			break 'b6;
		} else {
			v101 = v67;
			break 'b6;
		}
	}
	return v101;
}

/// `phase_encwords`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93ff6d6041e233f5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14592), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15616), 32);
			v83 = (l64(v21)[first(&v2) & 7] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i56e3d84f1c6f726d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i6a0f5c0f82cd93f0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16640), 32);
					v128 = (l64(v21)[first(&v124) & 7] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i3bbb605e3a3a805a(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						ia1fb18ac5e87c7ca(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 2]))), v2);
		v149 = lo::<2, 4>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v155 = i95db54d5b1b040e2(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i940de1029cafe176(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v41: R<2>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v104: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v155: R<2>;
	let mut v151: u32;
	let mut v153: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v303: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v353: u32;
	let mut v354: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v397: u32;
	let mut v398: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v446: u32;
	let mut v451: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v580: u32;
	let mut v581: u64;
	let mut v582: u32;
	let mut v583: u64;
	let mut v585: u64;
	let mut v589: u32;
	let mut v594: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u32;
	let mut v726: u64;
	let mut v728: u64;
	let mut v732: u32;
	let mut v737: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v866: u32;
	let mut v867: u64;
	let mut v868: u32;
	let mut v869: u64;
	let mut v871: u64;
	let mut v875: u32;
	let mut v880: u64;
	let mut v881: u32;
	let mut v882: u64;
	let mut v885: u32;
	let mut v886: u64;
	let mut v889: u32;
	let mut v890: u64;
	let mut v893: u32;
	let mut v894: u64;
	let mut v897: u32;
	let mut v898: u64;
	let mut v901: u32;
	let mut v902: u64;
	let mut v905: u32;
	let mut v906: u64;
	let mut v909: u32;
	let mut v910: u64;
	let mut v913: u32;
	let mut v914: u64;
	let mut v917: u32;
	let mut v918: u64;
	let mut v921: u32;
	let mut v922: u64;
	let mut v925: u32;
	let mut v926: u64;
	let mut v929: u32;
	let mut v930: u64;
	let mut v933: u32;
	let mut v934: u64;
	let mut v937: u32;
	let mut v938: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v945: u32;
	let mut v946: u64;
	let mut v949: u32;
	let mut v950: u64;
	let mut v953: u32;
	let mut v954: u64;
	let mut v957: u32;
	let mut v958: u64;
	let mut v961: u32;
	let mut v962: u64;
	let mut v965: u32;
	let mut v966: u64;
	let mut v969: u32;
	let mut v970: u64;
	let mut v973: u32;
	let mut v974: u64;
	let mut v977: u32;
	let mut v978: u64;
	let mut v981: u32;
	let mut v982: u64;
	let mut v985: u32;
	let mut v986: u64;
	let mut v989: u32;
	let mut v990: u64;
	let mut v993: u32;
	let mut v994: u64;
	let mut v997: u32;
	let mut v998: u64;
	let mut v1001: u32;
	let mut v1002: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1009: u32;
	let mut v1010: u64;
	let mut v1011: u32;
	let mut v1012: u64;
	let mut v1014: u64;
	let mut v1018: u32;
	let mut v1023: u64;
	let mut v1024: u32;
	let mut v1025: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1152: u32;
	let mut v1153: u64;
	let mut v1154: u32;
	let mut v1155: u64;
	let mut v1157: u64;
	let mut v1161: u32;
	let mut v1166: u64;
	let mut v1167: u32;
	let mut v1168: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1295: u32;
	let mut v1296: u64;
	let mut v1297: u32;
	let mut v1298: u64;
	let mut v1300: u64;
	let mut v1304: u32;
	let mut v1309: u64;
	let mut v1310: u32;
	let mut v1311: u64;
	let mut v1314: u32;
	let mut v1315: u64;
	let mut v1318: u32;
	let mut v1319: u64;
	let mut v1322: u32;
	let mut v1323: u64;
	let mut v1326: u32;
	let mut v1327: u64;
	let mut v1330: u32;
	let mut v1331: u64;
	let mut v1334: u32;
	let mut v1335: u64;
	let mut v1338: u32;
	let mut v1339: u64;
	let mut v1342: u32;
	let mut v1343: u64;
	let mut v1346: u32;
	let mut v1347: u64;
	let mut v1350: u32;
	let mut v1351: u64;
	let mut v1354: u32;
	let mut v1355: u64;
	let mut v1358: u32;
	let mut v1359: u64;
	let mut v1362: u32;
	let mut v1363: u64;
	let mut v1366: u32;
	let mut v1367: u64;
	let mut v1370: u32;
	let mut v1371: u64;
	let mut v1374: u32;
	let mut v1375: u64;
	let mut v1378: u32;
	let mut v1379: u64;
	let mut v1382: u32;
	let mut v1383: u64;
	let mut v1386: u32;
	let mut v1387: u64;
	let mut v1390: u32;
	let mut v1391: u64;
	let mut v1394: u32;
	let mut v1395: u64;
	let mut v1398: u32;
	let mut v1399: u64;
	let mut v1402: u32;
	let mut v1403: u64;
	let mut v1406: u32;
	let mut v1407: u64;
	let mut v1410: u32;
	let mut v1411: u64;
	let mut v1414: u32;
	let mut v1415: u64;
	let mut v1418: u32;
	let mut v1419: u64;
	let mut v1422: u32;
	let mut v1423: u64;
	let mut v1426: u32;
	let mut v1427: u64;
	let mut v1430: u32;
	let mut v1431: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1438: u32;
	let mut v1439: u64;
	let mut v1440: u32;
	let mut v1441: u64;
	let mut v1443: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (cx.fp as u64).wrapping_add(7936);
	v98 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v100 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v104 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v105 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v109 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v95) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v127 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v132 = (((v123.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v133 = cge_r(v127, splat(v132 as u32));
			v134 = v133;
			v135 = bic_r(v41, v134);
			v136 = any(&v135);
			if v136 {
				'b8: {
					v139 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v140 = (v139 != 0u32);
					if v140 {
						v155 = splat(if v140 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v151 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v153 = bsl_r(v135, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v155 = v153;
						break 'b8;
					}
				}
				v156 = bsl_r(v135, v155, v133);
				v143 = v156;
				break 'b7;
			} else {
				v143 = v133;
				break 'b7;
			}
		}
		v144 = v143;
		v145 = and_r(v41, v144);
		v146 = bic_r(v41, v145);
		v147 = any(&v146);
		if v147 {
			'b13: {
				v158 = v116.wrapping_add(16u64);
				v159 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v159.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v165 = v113.wrapping_add(16u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v166);
					(((v167.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v170 = (((v165 as u64)) as *const u32).read_unaligned();
					v171 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v170);
					(((v171.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v165 as u64)) as *const u32).read_unaligned();
					v175 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v174);
					(((v175.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v165 as u64)) as *const u32).read_unaligned();
					v179 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v178);
					(((v179.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v165 as u64)) as *const u32).read_unaligned();
					v183 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v182);
					(((v183.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v165 as u64)) as *const u32).read_unaligned();
					v187 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v186);
					(((v187.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v165 as u64)) as *const u32).read_unaligned();
					v191 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v190);
					(((v191.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v165 as u64)) as *const u32).read_unaligned();
					v195 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v194);
					(((v195.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v165 as u64)) as *const u32).read_unaligned();
					v199 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v198);
					(((v199.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v165 as u64)) as *const u32).read_unaligned();
					v203 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v202);
					(((v203.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v165 as u64)) as *const u32).read_unaligned();
					v207 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v206);
					(((v207.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v165 as u64)) as *const u32).read_unaligned();
					v211 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v210);
					(((v211.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v165 as u64)) as *const u32).read_unaligned();
					v215 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v214);
					(((v215.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v218 = (((v165 as u64)) as *const u32).read_unaligned();
					v219 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v218);
					(((v219.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v165 as u64)) as *const u32).read_unaligned();
					v223 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v222);
					(((v223.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v165 as u64)) as *const u32).read_unaligned();
					v227 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v226);
					(((v227.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v165 as u64)) as *const u32).read_unaligned();
					v231 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v230);
					(((v231.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v165 as u64)) as *const u32).read_unaligned();
					v235 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v234);
					(((v235.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v165 as u64)) as *const u32).read_unaligned();
					v239 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v238);
					(((v239.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v165 as u64)) as *const u32).read_unaligned();
					v243 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v242);
					(((v243.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v165 as u64)) as *const u32).read_unaligned();
					v247 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v246);
					(((v247.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v165 as u64)) as *const u32).read_unaligned();
					v251 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v250);
					(((v251.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v165 as u64)) as *const u32).read_unaligned();
					v255 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v254);
					(((v255.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v165 as u64)) as *const u32).read_unaligned();
					v259 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v258);
					(((v259.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v165 as u64)) as *const u32).read_unaligned();
					v263 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v262);
					(((v263.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v165 as u64)) as *const u32).read_unaligned();
					v267 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v266);
					(((v267.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v165 as u64)) as *const u32).read_unaligned();
					v271 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v270);
					(((v271.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v165 as u64)) as *const u32).read_unaligned();
					v275 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v274);
					(((v275.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v165 as u64)) as *const u32).read_unaligned();
					v279 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v278);
					(((v279.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v165 as u64)) as *const u32).read_unaligned();
					v283 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v282);
					(((v283.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v165 as u64)) as *const u32).read_unaligned();
					v287 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v286);
					(((v287.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v165 as u64)) as *const u32).read_unaligned();
					v291 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v290);
					(((v291.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v294 = (((v165 as u64)) as *const u32).read_unaligned();
					v295 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v294);
					v296 = (((v165 as u64)) as *const u32).read_unaligned();
					v297 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v296);
					v299 = (((v297.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v295, v299);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v303 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v303.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v308 = v113.wrapping_add(20u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					v310 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v309);
					(((v310.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v313 = (((v308 as u64)) as *const u32).read_unaligned();
					v314 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v313);
					(((v314.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v317 = (((v308 as u64)) as *const u32).read_unaligned();
					v318 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v317);
					(((v318.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v321 = (((v308 as u64)) as *const u32).read_unaligned();
					v322 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v321);
					(((v322.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v325 = (((v308 as u64)) as *const u32).read_unaligned();
					v326 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v325);
					(((v326.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v329 = (((v308 as u64)) as *const u32).read_unaligned();
					v330 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v329);
					(((v330.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v333 = (((v308 as u64)) as *const u32).read_unaligned();
					v334 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v333);
					(((v334.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v337 = (((v308 as u64)) as *const u32).read_unaligned();
					v338 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v337);
					(((v338.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v341 = (((v308 as u64)) as *const u32).read_unaligned();
					v342 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v341);
					(((v342.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v345 = (((v308 as u64)) as *const u32).read_unaligned();
					v346 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v345);
					(((v346.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v349 = (((v308 as u64)) as *const u32).read_unaligned();
					v350 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v349);
					(((v350.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v353 = (((v308 as u64)) as *const u32).read_unaligned();
					v354 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v353);
					(((v354.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v357 = (((v308 as u64)) as *const u32).read_unaligned();
					v358 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v357);
					(((v358.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v361 = (((v308 as u64)) as *const u32).read_unaligned();
					v362 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v361);
					(((v362.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v365 = (((v308 as u64)) as *const u32).read_unaligned();
					v366 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v365);
					(((v366.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v369 = (((v308 as u64)) as *const u32).read_unaligned();
					v370 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v369);
					(((v370.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v373 = (((v308 as u64)) as *const u32).read_unaligned();
					v374 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v373);
					(((v374.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v377 = (((v308 as u64)) as *const u32).read_unaligned();
					v378 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v377);
					(((v378.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v381 = (((v308 as u64)) as *const u32).read_unaligned();
					v382 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v381);
					(((v382.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v385 = (((v308 as u64)) as *const u32).read_unaligned();
					v386 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v385);
					(((v386.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v389 = (((v308 as u64)) as *const u32).read_unaligned();
					v390 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v389);
					(((v390.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v393 = (((v308 as u64)) as *const u32).read_unaligned();
					v394 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v393);
					(((v394.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v397 = (((v308 as u64)) as *const u32).read_unaligned();
					v398 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v397);
					(((v398.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v401 = (((v308 as u64)) as *const u32).read_unaligned();
					v402 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v401);
					(((v402.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v405 = (((v308 as u64)) as *const u32).read_unaligned();
					v406 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v405);
					(((v406.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v409 = (((v308 as u64)) as *const u32).read_unaligned();
					v410 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v409);
					(((v410.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v413 = (((v308 as u64)) as *const u32).read_unaligned();
					v414 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v413);
					(((v414.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v417 = (((v308 as u64)) as *const u32).read_unaligned();
					v418 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v417);
					(((v418.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v421 = (((v308 as u64)) as *const u32).read_unaligned();
					v422 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v421);
					(((v422.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v425 = (((v308 as u64)) as *const u32).read_unaligned();
					v426 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v425);
					(((v426.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v429 = (((v308 as u64)) as *const u32).read_unaligned();
					v430 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v429);
					(((v430.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v433 = (((v308 as u64)) as *const u32).read_unaligned();
					v434 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v433);
					(((v434.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v437 = (((v308 as u64)) as *const u32).read_unaligned();
					v438 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v437);
					v439 = (((v308 as u64)) as *const u32).read_unaligned();
					v440 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v438, v442);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v446 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v446.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v451 = v113.wrapping_add(24u64);
					v452 = (((v451 as u64)) as *const u32).read_unaligned();
					v453 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v452);
					(((v453.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v456 = (((v451 as u64)) as *const u32).read_unaligned();
					v457 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v456);
					(((v457.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v460 = (((v451 as u64)) as *const u32).read_unaligned();
					v461 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v460);
					(((v461.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v464 = (((v451 as u64)) as *const u32).read_unaligned();
					v465 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v464);
					(((v465.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v468 = (((v451 as u64)) as *const u32).read_unaligned();
					v469 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v468);
					(((v469.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v472 = (((v451 as u64)) as *const u32).read_unaligned();
					v473 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v472);
					(((v473.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v476 = (((v451 as u64)) as *const u32).read_unaligned();
					v477 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v476);
					(((v477.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v480 = (((v451 as u64)) as *const u32).read_unaligned();
					v481 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v480);
					(((v481.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v484 = (((v451 as u64)) as *const u32).read_unaligned();
					v485 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v484);
					(((v485.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v488 = (((v451 as u64)) as *const u32).read_unaligned();
					v489 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v488);
					(((v489.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v492 = (((v451 as u64)) as *const u32).read_unaligned();
					v493 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v492);
					(((v493.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v496 = (((v451 as u64)) as *const u32).read_unaligned();
					v497 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v496);
					(((v497.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v500 = (((v451 as u64)) as *const u32).read_unaligned();
					v501 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v500);
					(((v501.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v504 = (((v451 as u64)) as *const u32).read_unaligned();
					v505 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v504);
					(((v505.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v508 = (((v451 as u64)) as *const u32).read_unaligned();
					v509 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v508);
					(((v509.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v512 = (((v451 as u64)) as *const u32).read_unaligned();
					v513 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v512);
					(((v513.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v516 = (((v451 as u64)) as *const u32).read_unaligned();
					v517 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v516);
					(((v517.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v520 = (((v451 as u64)) as *const u32).read_unaligned();
					v521 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v520);
					(((v521.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v524 = (((v451 as u64)) as *const u32).read_unaligned();
					v525 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v524);
					(((v525.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v528 = (((v451 as u64)) as *const u32).read_unaligned();
					v529 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v528);
					(((v529.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v532 = (((v451 as u64)) as *const u32).read_unaligned();
					v533 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v532);
					(((v533.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v536 = (((v451 as u64)) as *const u32).read_unaligned();
					v537 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v536);
					(((v537.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v540 = (((v451 as u64)) as *const u32).read_unaligned();
					v541 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v540);
					(((v541.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v544 = (((v451 as u64)) as *const u32).read_unaligned();
					v545 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v544);
					(((v545.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v548 = (((v451 as u64)) as *const u32).read_unaligned();
					v549 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v548);
					(((v549.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v552 = (((v451 as u64)) as *const u32).read_unaligned();
					v553 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v552);
					(((v553.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v556 = (((v451 as u64)) as *const u32).read_unaligned();
					v557 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v556);
					(((v557.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v560 = (((v451 as u64)) as *const u32).read_unaligned();
					v561 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v560);
					(((v561.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v564 = (((v451 as u64)) as *const u32).read_unaligned();
					v565 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v564);
					(((v565.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v568 = (((v451 as u64)) as *const u32).read_unaligned();
					v569 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v568);
					(((v569.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v572 = (((v451 as u64)) as *const u32).read_unaligned();
					v573 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v572);
					(((v573.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v576 = (((v451 as u64)) as *const u32).read_unaligned();
					v577 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v576);
					(((v577.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v580 = (((v451 as u64)) as *const u32).read_unaligned();
					v581 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v580);
					v582 = (((v451 as u64)) as *const u32).read_unaligned();
					v583 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v582);
					v585 = (((v583.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v581, v585);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v589 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v589.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v594 = v113.wrapping_add(28u64);
					v595 = (((v594 as u64)) as *const u32).read_unaligned();
					v596 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v595);
					(((v596.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v599 = (((v594 as u64)) as *const u32).read_unaligned();
					v600 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v599);
					(((v600.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v603 = (((v594 as u64)) as *const u32).read_unaligned();
					v604 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v603);
					(((v604.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v607 = (((v594 as u64)) as *const u32).read_unaligned();
					v608 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v607);
					(((v608.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v611 = (((v594 as u64)) as *const u32).read_unaligned();
					v612 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v611);
					(((v612.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v615 = (((v594 as u64)) as *const u32).read_unaligned();
					v616 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v615);
					(((v616.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v619 = (((v594 as u64)) as *const u32).read_unaligned();
					v620 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v619);
					(((v620.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v623 = (((v594 as u64)) as *const u32).read_unaligned();
					v624 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v623);
					(((v624.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v627 = (((v594 as u64)) as *const u32).read_unaligned();
					v628 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v627);
					(((v628.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v631 = (((v594 as u64)) as *const u32).read_unaligned();
					v632 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v631);
					(((v632.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v635 = (((v594 as u64)) as *const u32).read_unaligned();
					v636 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v635);
					(((v636.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v639 = (((v594 as u64)) as *const u32).read_unaligned();
					v640 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v639);
					(((v640.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v643 = (((v594 as u64)) as *const u32).read_unaligned();
					v644 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v643);
					(((v644.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v647 = (((v594 as u64)) as *const u32).read_unaligned();
					v648 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v647);
					(((v648.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v651 = (((v594 as u64)) as *const u32).read_unaligned();
					v652 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v651);
					(((v652.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v655 = (((v594 as u64)) as *const u32).read_unaligned();
					v656 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v655);
					(((v656.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v659 = (((v594 as u64)) as *const u32).read_unaligned();
					v660 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v659);
					(((v660.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v663 = (((v594 as u64)) as *const u32).read_unaligned();
					v664 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v663);
					(((v664.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v667 = (((v594 as u64)) as *const u32).read_unaligned();
					v668 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v667);
					(((v668.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v671 = (((v594 as u64)) as *const u32).read_unaligned();
					v672 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v671);
					(((v672.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v675 = (((v594 as u64)) as *const u32).read_unaligned();
					v676 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v675);
					(((v676.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v679 = (((v594 as u64)) as *const u32).read_unaligned();
					v680 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v679);
					(((v680.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v683 = (((v594 as u64)) as *const u32).read_unaligned();
					v684 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v683);
					(((v684.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v687 = (((v594 as u64)) as *const u32).read_unaligned();
					v688 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v687);
					(((v688.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v691 = (((v594 as u64)) as *const u32).read_unaligned();
					v692 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v691);
					(((v692.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v695 = (((v594 as u64)) as *const u32).read_unaligned();
					v696 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v695);
					(((v696.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v699 = (((v594 as u64)) as *const u32).read_unaligned();
					v700 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v699);
					(((v700.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v703 = (((v594 as u64)) as *const u32).read_unaligned();
					v704 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v703);
					(((v704.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v707 = (((v594 as u64)) as *const u32).read_unaligned();
					v708 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v707);
					(((v708.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v711 = (((v594 as u64)) as *const u32).read_unaligned();
					v712 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v711);
					(((v712.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v715 = (((v594 as u64)) as *const u32).read_unaligned();
					v716 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v715);
					(((v716.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v719 = (((v594 as u64)) as *const u32).read_unaligned();
					v720 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v719);
					(((v720.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v723 = (((v594 as u64)) as *const u32).read_unaligned();
					v724 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v723);
					v725 = (((v594 as u64)) as *const u32).read_unaligned();
					v726 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v725);
					v728 = (((v726.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v724, v728);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v732 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v732.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v737 = v113.wrapping_add(32u64);
					v738 = (((v737 as u64)) as *const u32).read_unaligned();
					v739 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v738);
					(((v739.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v742 = (((v737 as u64)) as *const u32).read_unaligned();
					v743 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v742);
					(((v743.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v746 = (((v737 as u64)) as *const u32).read_unaligned();
					v747 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v746);
					(((v747.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v750 = (((v737 as u64)) as *const u32).read_unaligned();
					v751 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v750);
					(((v751.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v754 = (((v737 as u64)) as *const u32).read_unaligned();
					v755 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v754);
					(((v755.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v758 = (((v737 as u64)) as *const u32).read_unaligned();
					v759 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v758);
					(((v759.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v762 = (((v737 as u64)) as *const u32).read_unaligned();
					v763 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v762);
					(((v763.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v766 = (((v737 as u64)) as *const u32).read_unaligned();
					v767 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v766);
					(((v767.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v770 = (((v737 as u64)) as *const u32).read_unaligned();
					v771 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v770);
					(((v771.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v774 = (((v737 as u64)) as *const u32).read_unaligned();
					v775 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v774);
					(((v775.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v778 = (((v737 as u64)) as *const u32).read_unaligned();
					v779 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v778);
					(((v779.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v782 = (((v737 as u64)) as *const u32).read_unaligned();
					v783 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v782);
					(((v783.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v786 = (((v737 as u64)) as *const u32).read_unaligned();
					v787 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v786);
					(((v787.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v790 = (((v737 as u64)) as *const u32).read_unaligned();
					v791 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v790);
					(((v791.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v794 = (((v737 as u64)) as *const u32).read_unaligned();
					v795 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v794);
					(((v795.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v798 = (((v737 as u64)) as *const u32).read_unaligned();
					v799 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v798);
					(((v799.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v802 = (((v737 as u64)) as *const u32).read_unaligned();
					v803 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v802);
					(((v803.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v806 = (((v737 as u64)) as *const u32).read_unaligned();
					v807 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v806);
					(((v807.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v810 = (((v737 as u64)) as *const u32).read_unaligned();
					v811 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v810);
					(((v811.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v814 = (((v737 as u64)) as *const u32).read_unaligned();
					v815 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v814);
					(((v815.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v818 = (((v737 as u64)) as *const u32).read_unaligned();
					v819 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v818);
					(((v819.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v822 = (((v737 as u64)) as *const u32).read_unaligned();
					v823 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v822);
					(((v823.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v826 = (((v737 as u64)) as *const u32).read_unaligned();
					v827 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v826);
					(((v827.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v830 = (((v737 as u64)) as *const u32).read_unaligned();
					v831 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v830);
					(((v831.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v834 = (((v737 as u64)) as *const u32).read_unaligned();
					v835 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v834);
					(((v835.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v838 = (((v737 as u64)) as *const u32).read_unaligned();
					v839 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v838);
					(((v839.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v842 = (((v737 as u64)) as *const u32).read_unaligned();
					v843 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v842);
					(((v843.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v846 = (((v737 as u64)) as *const u32).read_unaligned();
					v847 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v846);
					(((v847.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v850 = (((v737 as u64)) as *const u32).read_unaligned();
					v851 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v850);
					(((v851.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v854 = (((v737 as u64)) as *const u32).read_unaligned();
					v855 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v854);
					(((v855.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v858 = (((v737 as u64)) as *const u32).read_unaligned();
					v859 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v858);
					(((v859.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v862 = (((v737 as u64)) as *const u32).read_unaligned();
					v863 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v862);
					(((v863.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v866 = (((v737 as u64)) as *const u32).read_unaligned();
					v867 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v866);
					v868 = (((v737 as u64)) as *const u32).read_unaligned();
					v869 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v868);
					v871 = (((v869.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v867, v871);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v875 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v875.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v880 = v113.wrapping_add(36u64);
					v881 = (((v880 as u64)) as *const u32).read_unaligned();
					v882 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v881);
					(((v882.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v885 = (((v880 as u64)) as *const u32).read_unaligned();
					v886 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v885);
					(((v886.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v889 = (((v880 as u64)) as *const u32).read_unaligned();
					v890 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v889);
					(((v890.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v893 = (((v880 as u64)) as *const u32).read_unaligned();
					v894 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v893);
					(((v894.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v897 = (((v880 as u64)) as *const u32).read_unaligned();
					v898 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v897);
					(((v898.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v901 = (((v880 as u64)) as *const u32).read_unaligned();
					v902 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v901);
					(((v902.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v905 = (((v880 as u64)) as *const u32).read_unaligned();
					v906 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v905);
					(((v906.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v909 = (((v880 as u64)) as *const u32).read_unaligned();
					v910 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v909);
					(((v910.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v913 = (((v880 as u64)) as *const u32).read_unaligned();
					v914 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v913);
					(((v914.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v917 = (((v880 as u64)) as *const u32).read_unaligned();
					v918 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v917);
					(((v918.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v921 = (((v880 as u64)) as *const u32).read_unaligned();
					v922 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v921);
					(((v922.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v925 = (((v880 as u64)) as *const u32).read_unaligned();
					v926 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v925);
					(((v926.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v929 = (((v880 as u64)) as *const u32).read_unaligned();
					v930 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v929);
					(((v930.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v933 = (((v880 as u64)) as *const u32).read_unaligned();
					v934 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v933);
					(((v934.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v937 = (((v880 as u64)) as *const u32).read_unaligned();
					v938 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v937);
					(((v938.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v941 = (((v880 as u64)) as *const u32).read_unaligned();
					v942 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v941);
					(((v942.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v945 = (((v880 as u64)) as *const u32).read_unaligned();
					v946 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v945);
					(((v946.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v949 = (((v880 as u64)) as *const u32).read_unaligned();
					v950 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v949);
					(((v950.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v953 = (((v880 as u64)) as *const u32).read_unaligned();
					v954 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v953);
					(((v954.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v957 = (((v880 as u64)) as *const u32).read_unaligned();
					v958 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v957);
					(((v958.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v961 = (((v880 as u64)) as *const u32).read_unaligned();
					v962 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v961);
					(((v962.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v965 = (((v880 as u64)) as *const u32).read_unaligned();
					v966 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v965);
					(((v966.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v969 = (((v880 as u64)) as *const u32).read_unaligned();
					v970 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v969);
					(((v970.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v973 = (((v880 as u64)) as *const u32).read_unaligned();
					v974 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v973);
					(((v974.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v977 = (((v880 as u64)) as *const u32).read_unaligned();
					v978 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v977);
					(((v978.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v981 = (((v880 as u64)) as *const u32).read_unaligned();
					v982 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v981);
					(((v982.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v985 = (((v880 as u64)) as *const u32).read_unaligned();
					v986 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v985);
					(((v986.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v989 = (((v880 as u64)) as *const u32).read_unaligned();
					v990 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v989);
					(((v990.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v993 = (((v880 as u64)) as *const u32).read_unaligned();
					v994 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v993);
					(((v994.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v997 = (((v880 as u64)) as *const u32).read_unaligned();
					v998 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v997);
					(((v998.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1001 = (((v880 as u64)) as *const u32).read_unaligned();
					v1002 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1001);
					(((v1002.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1005 = (((v880 as u64)) as *const u32).read_unaligned();
					v1006 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1005);
					(((v1006.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1009 = (((v880 as u64)) as *const u32).read_unaligned();
					v1010 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1009);
					v1011 = (((v880 as u64)) as *const u32).read_unaligned();
					v1012 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1011);
					v1014 = (((v1012.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1010, v1014);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1018 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v1018.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1023 = v113.wrapping_add(40u64);
					v1024 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1025 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1024);
					(((v1025.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1028 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1029 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1028);
					(((v1029.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1032 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1033 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1032);
					(((v1033.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1036 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1037 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1036);
					(((v1037.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1040 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1041 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1040);
					(((v1041.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1044 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1045 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1044);
					(((v1045.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1048 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1049 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1048);
					(((v1049.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1052 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1053 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1052);
					(((v1053.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1056 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1057 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1056);
					(((v1057.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1060 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1061 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1060);
					(((v1061.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1064 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1065 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1064);
					(((v1065.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1068 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1069 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1068);
					(((v1069.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1072 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1073 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1072);
					(((v1073.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1076 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1077 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1076);
					(((v1077.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1080 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1081 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1080);
					(((v1081.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1084 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1085 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1084);
					(((v1085.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1088 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1089 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1088);
					(((v1089.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1092 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1093 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1092);
					(((v1093.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1096 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1097 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1096);
					(((v1097.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1100 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1101 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1100);
					(((v1101.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1104 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1105 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1104);
					(((v1105.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1108 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1109 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1108);
					(((v1109.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1112 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1113 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1112);
					(((v1113.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1116 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1117 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1116);
					(((v1117.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1120 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1120);
					(((v1121.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1124 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1124);
					(((v1125.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1128 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1128);
					(((v1129.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1132 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1133 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1132);
					(((v1133.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1136 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1136);
					(((v1137.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1140 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1141 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1140);
					(((v1141.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1144 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1145 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1144);
					(((v1145.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1148 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1149 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1148);
					(((v1149.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1152 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1153 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1152);
					v1154 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1155 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1154);
					v1157 = (((v1155.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1153, v1157);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1161 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v1161.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1166 = v113.wrapping_add(44u64);
					v1167 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1167);
					(((v1168.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1171 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1172 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1171);
					(((v1172.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1176 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1175);
					(((v1176.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1180 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1179);
					(((v1180.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1184 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1183);
					(((v1184.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1188 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1187);
					(((v1188.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1192 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1191);
					(((v1192.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1196 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1195);
					(((v1196.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1200 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1199);
					(((v1200.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1204 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1203);
					(((v1204.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1208 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1207);
					(((v1208.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1211 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1212 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1211);
					(((v1212.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1216 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1215);
					(((v1216.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1219 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1220 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1219);
					(((v1220.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1224 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1223);
					(((v1224.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1228 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1227);
					(((v1228.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1232 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1231);
					(((v1232.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1236 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1235);
					(((v1236.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1240 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1239);
					(((v1240.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1244 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1243);
					(((v1244.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1248 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1247);
					(((v1248.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1252 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1251);
					(((v1252.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1256 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1255);
					(((v1256.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1260 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1259);
					(((v1260.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1264 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1263);
					(((v1264.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1268 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1267);
					(((v1268.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1272 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1271);
					(((v1272.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1276 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1275);
					(((v1276.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1280 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1279);
					(((v1280.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1284 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1283);
					(((v1284.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1288 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1287);
					(((v1288.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1291 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1292 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1291);
					(((v1292.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1295 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1296 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1295);
					v1297 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1298 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1297);
					v1300 = (((v1298.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1296, v1300);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1304 = (((v158 as u64)) as *const u32).read_unaligned();
			if ((((v1304.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1309 = v113.wrapping_add(48u64);
				v1310 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1311 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1310);
				(((v1311.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1314 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1315 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1314);
				(((v1315.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1318 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1319 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1318);
				(((v1319.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1322 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1323 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1322);
				(((v1323.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1326 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1327 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1326);
				(((v1327.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1330 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1331 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1330);
				(((v1331.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1334 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1335 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1334);
				(((v1335.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1338 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1339 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1338);
				(((v1339.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1342 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1343 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1342);
				(((v1343.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1346 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1347 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1346);
				(((v1347.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1350 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1351 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1350);
				(((v1351.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1354 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1355 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1354);
				(((v1355.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1358 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1359 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1358);
				(((v1359.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1362 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1363 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1362);
				(((v1363.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1366 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1367 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1366);
				(((v1367.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1370 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1371 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1370);
				(((v1371.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1374 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1375 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1374);
				(((v1375.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1378 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1379 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1378);
				(((v1379.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1382 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1383 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1382);
				(((v1383.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1386 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1387 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1386);
				(((v1387.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1390 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1391 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1390);
				(((v1391.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1394 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1395 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1394);
				(((v1395.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1398 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1399 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1398);
				(((v1399.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1402 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1403 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1402);
				(((v1403.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1406 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1407 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1406);
				(((v1407.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1410 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1411 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1410);
				(((v1411.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1414 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1415 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1414);
				(((v1415.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1418 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1419 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1418);
				(((v1419.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1422 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1423 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1422);
				(((v1423.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1426 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1427 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1426);
				(((v1427.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1430 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1431 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1430);
				(((v1431.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1434 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1435 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1434);
				(((v1435.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1438 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1439 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1438);
				v1440 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1441 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1440);
				v1443 = (((v1441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1439, v1443);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i941d0eea6825cffb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v46 > 1u32)) {
					v60 = v46;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v44.wrapping_mul(v60);
			v56 = v61;
			break 'b3;
		}
	}
	return v56;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94e4fb371188d2fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v4: R<2>;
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
		v13 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v21, v18);
		v24 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v28);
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

/// `enc_sampled`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94eaaac636b2cc13(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

