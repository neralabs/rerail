//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic327a8a9df8108a2(cx: Cx) {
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
	i90d5441aed953075(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic358f8a328872f1e(cx: Cx) {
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
	idb447673a327d191(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic35b482ab33797c4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 376);
			v19 = fla((fp as u64).wrapping_add(40192), 376);
			v20 = (fp as u64).wrapping_add(52224);
			i175e58e74df58048(cx, fp.wrapping_add(76800), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(94720);
			cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v22 as u64); 8], &v1, 376);
			v25 = fla((fp as u64).wrapping_add(40496), 376);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(40472), 376);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(40456), 376);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(40464), 376);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(64512), 4);
			v35 = fla((fp as u64).wrapping_add(20224), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(40192), &v1, 376);
			v38 = i71c83383526e9146(cx, fp.wrapping_add(33280), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i8a7470ca59e482e1(cx, fp.wrapping_add(33280), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, a3);
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = i8a7470ca59e482e1(cx, fp.wrapping_add(33280), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, a4), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = i71c83383526e9146(cx, fp.wrapping_add(33280), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `ord_place`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic35dbfa1b7782778(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v11 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = ide9fd162943d9865(cx, fp.wrapping_add(7680), v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, splat(a4 as u32));
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic3ac88bda82f67b2(cx: Cx) {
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
	i44c7647d2d3014ed(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `unheld_one`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic3bb5956d6db388a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = ibc5b3c8b74aea4b3(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i299e36266d815bf7(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = i51bde785418e9ecf(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i299e36266d815bf7(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											i4dc1b9be3c775291(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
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
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v109 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v108 as u64)).wrapping_add((a6 as u64))) as *mut u8, v109, 1, v47, splat((-1i64 as i32) as u32));
							i09fa657c5d9a2d40(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `ch_pv_agg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic3dad1ebbdbaa607(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = ceq_r(a3, splat(4294967294u32 as u32));
		v13 = orr_r(v11, ceq_r(a3, splat(4294967295u32 as u32)));
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = id58e5bfca8a3b409(cx, fp.wrapping_add(9728), v15, a0, a1, a3);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 2])), v13);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v13;
			break 'b3;
		}
	}
	'b6: {
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32(add64(a2, splat64(36u64 as u64)), v26);
			v32 = lda_u32(add64(a2, splat64(40u64 as u64)), v26);
			v34 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v26);
			v35 = i577f513c44605e6f(cx, fp.wrapping_add(17408), v26, a0, v34, a3, splat(2u32 as u32));
			v36 = i8fa23a8e6c7666e4(cx, fp.wrapping_add(9728), v26, a1, v30, v32, v35);
			v37 = bsl_r(v26, v36, splat(4294967295u32 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v40;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic3edf8b6d885ee03(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v57: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v31 = and_r(a1, splat(255u32 as u32));
		v33 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v37 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(253u32 as u32));
		v38 = and_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			v42 = lda_u64(add64(a0, splat64(232u64 as u64)), v38);
			v43 = add64(a0, splat64(192u64 as u64));
			v44 = lda_u64(v43, v38);
			v45 = lda_u64(v43, v38);
			v47 = lda_u32(add64(a0, splat64(200u64 as u64)), v38);
			v48 = add_r(splat(4u32 as u32), v31);
			v50 = lda_u32_o(add64(v45, splat64(324u64 as u64)), v38);
			v57 = lda_u32_o(add64(v44, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, v47), v48))), R([vdupq_n_u32(0); 2]))), v38);
			v62 = lda_u64_o(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v57)), R([vdupq_n_u32(0); 2]))), v38);
			v63 = v62;
			(v66, v67) = (v38, v63);
			break 'b3;
		} else {
			(v66, v67) = (v10, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v68 = bic_r(v3, v66);
		v69 = any(&v68);
		if v69 {
			'b9: {
				v71 = add64(a0, splat64(176u64 as u64));
				v72 = lda_u64(v71, v68);
				v73 = add64(a0, splat64(192u64 as u64));
				v74 = lda_u64(v73, v68);
				v75 = lda_u64(v73, v68);
				v76 = add64(a0, splat64(200u64 as u64));
				v77 = lda_u32(v76, v68);
				v79 = lda_u32_o(add64(v75, splat64(324u64 as u64)), v68);
				v86 = lda_u32_o(add64(v74, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v79, v77), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
				v87 = i2856a13ffde33794(cx, fp.wrapping_add(12288), v68, v72, v86, v31);
				v88 = add64(a0, splat64(184u64 as u64));
				v89 = lda_u64(v88, v68);
				v90 = lda_u64(v71, v68);
				v94 = lda_u32_o(add64(v90, cat_w(add_r(v87, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
				v95 = i7baeab61bf5819cd(cx, fp.wrapping_add(12288), v68, v89, v94);
				v96 = lda_u64(v71, v68);
				v98 = cat_w(add_r(v87, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v100 = lda_u32_o(add64(v96, v98), v68);
				v104 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v100.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v105 = and_r(v68, v104);
				v106 = bic_r(v68, v104);
				v107 = any(&v105);
				if v107 {
					v112 = lda_u64(v88, v105);
					v114 = i5ca7bb0157efcb52(cx, fp.wrapping_add(12288), v105, v112, add64(a0, splat64(208u64 as u64)), v95);
					v117 = v114;
					break 'b9;
				} else {
					v117 = splat(v16 as u32);
					break 'b9;
				}
			}
			'b12: {
				v118 = bsl_r(v106, splat(4294967295u32 as u32), v117);
				v120 = cne_r(v118, splat(4294967295u32 as u32));
				v121 = and_r(v68, v120);
				v122 = any(&v121);
				if v122 {
					v124 = add64(a0, splat64(208u64 as u64));
					v125 = fla((fp as u64).wrapping_add(17920), 56);
					cpy(at((fp as u64).wrapping_add(17920), iota(0), 56), l64(v124), &v121, 56);
					v127 = ld_u64(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
					v128 = fla((fp as u64).wrapping_add(17952), 56);
					v129 = ld_u32(((fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
					v134 = lda_u32_o(add64(v127, mul64(cat_w(add_r(v129, v118), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v121);
					v135 = if7c502eb9662b5bd(cx, fp.wrapping_add(20480), v121, a0, v134);
					v136 = lda_u64(v73, v121);
					v137 = lda_u64(v73, v121);
					v138 = lda_u32(v76, v121);
					v139 = add_r(splat(4u32 as u32), v31);
					v141 = lda_u32_o(add64(v137, splat64(324u64 as u64)), v121);
					v148 = lda_u32_o(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v141, v138), v139))), R([vdupq_n_u32(0); 2]))), v121);
					v149 = i76a67fe81132699f(cx, fp.wrapping_add(12288), v121, v135, v148, v33);
					v150 = bsl_w(v121, v149, v67);
					v151 = orr_r(v66, v121);
					(v154, v155) = (v151, v150);
					break 'b12;
				} else {
					(v154, v155) = (v66, v67);
					break 'b12;
				}
			}
			v156 = bic_r(v68, v154);
			v157 = any(&v156);
			if v157 {
				'b17: {
					v159 = lda_u64(v73, v156);
					v160 = lda_u64(v73, v156);
					v161 = lda_u32(v76, v156);
					v163 = lda_u32_o(add64(v160, splat64(324u64 as u64)), v156);
					v170 = lda_u32_o(add64(v159, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v163, v161), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v156);
					v171 = v170;
					v172 = lda_u64(v71, v156);
					v174 = lda_u32_o(add64(v172, v98), v156);
					v177 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v174.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v178 = v177;
					v179 = and_r(v156, v178);
					v180 = any(&v179);
					if v180 {
						v183 = lda_u64(v71, v179);
						v185 = lda_u32_o(add64(v183, v98), v179);
						v189 = bsl_r(v179, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v185.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), v177);
						v192 = v189;
						break 'b17;
					} else {
						v192 = v177;
						break 'b17;
					}
				}
				'b20: {
					v193 = v192;
					v194 = and_r(v156, v193);
					v196 = bsl_r(v194, sub_r(R([vdupq_n_u32(0); 2]), v171), v171);
					v197 = lda_u64(v73, v156);
					v198 = lda_u64(v73, v156);
					v199 = lda_u32(v76, v156);
					v200 = add_r(splat(4u32 as u32), v31);
					v202 = lda_u32_o(add64(v198, splat64(324u64 as u64)), v156);
					v209 = lda_u32_o(add64(v197, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v202, v199), v200))), R([vdupq_n_u32(0); 2]))), v156);
					v210 = lda_u64(v88, v156);
					v211 = add64(a0, splat64(208u64 as u64));
					v212 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(12288), v156, v210, v211, v95);
					v214 = cne_r(and_r(v209, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v217 = and_r(v214, cne_r(v212, splat(4294967295u32 as u32)));
					v218 = and_r(v156, v217);
					v219 = any(&v218);
					if v219 {
						v221 = i4cc20df3f4370413(cx, fp.wrapping_add(12288), v218, a0, v211, v212, v209, v33);
						v222 = bsl_w(v218, v221, v155);
						v223 = orr_r(v154, v218);
						(v226, v227) = (v223, v222);
						break 'b20;
					} else {
						(v226, v227) = (v154, v155);
						break 'b20;
					}
				}
				v228 = bic_r(v156, v226);
				v229 = any(&v228);
				if v229 {
					'b25: {
						v231 = lda_u64(v71, v228);
						v233 = lda_u32_o(add64(v231, v98), v228);
						v235 = cne_r(and_r(v233, splat(536870912u32 as u32)), splat(0u32 as u32));
						v239 = and_r(v235, cne_r(and_r(v209, splat(1073741824u32 as u32)), splat(0u32 as u32)));
						v240 = and_r(v228, v239);
						v241 = any(&v240);
						if v241 {
							v244 = lda_u64(v71, v240);
							v248 = lda_u32_o(add64(v244, cat_w(add_r(v87, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v240);
							v250 = ceq_r(v33, sub_r(v248, splat(1u32 as u32)));
							v253 = orr_r(v250, ceq_r(v209, splat(2147483647u32 as u32)));
							v254 = and_r(v240, v253);
							v255 = bsl_w(v254, splat64((0i64 as i64) as u64), v227);
							v256 = orr_r(v226, v254);
							v257 = bic_r(v240, v256);
							v259 = bsl_r(v257, sub_r(R([vdupq_n_u32(0); 2]), v196), v196);
							v261 = bsl_r(v257, and_r(v209, splat(1073741823u32 as u32)), v209);
							(v264, v265, v266, v267) = (v256, v259, v261, v255);
							break 'b25;
						} else {
							(v264, v265, v266, v267) = (v226, v196, v209, v227);
							break 'b25;
						}
					}
					v268 = bic_r(v228, v264);
					v269 = any(&v268);
					if v269 {
						v271 = lda_u64(v71, v268);
						v273 = lda_u32_o(add64(v271, v98), v268);
						v276 = ia6427aa03ce36e86(cx, fp.wrapping_add(12288), v268, a0, v95, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v273.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v265);
						v277 = lda_u64(v88, v268);
						v278 = ic7b6de6d256d07ee(cx, fp.wrapping_add(12288), v268, a0, v277, v95, v276, v266, v33);
						v279 = bsl_w(v268, v278, v267);
						v110 = v279;
						break 'b8;
					} else {
						v110 = v267;
						break 'b8;
					}
				} else {
					v110 = v227;
					break 'b8;
				}
			} else {
				v110 = v155;
				break 'b8;
			}
		} else {
			v110 = v67;
			break 'b8;
		}
	}
	return v110;
}

/// `order_passes_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic40248b3c01a04be(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v4: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(30208), v4);
	v51 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(30208), v4, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(30208), v4, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v4, v95);
			v97 = bic_r(v4, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 144);
				v101 = fla((fp as u64).wrapping_add(24576), 144);
				ifa9879364c6f74b1(cx, fp.wrapping_add(30208), v97, v48, v62, v65);
				v103 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v97, 144);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(44544), &v97, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = if4d177b29973b08b(cx, fp.wrapping_add(30208), v97, v48, v111);
				v113 = i770697943f7459da(cx, fp.wrapping_add(30208), v97, v100);
				v114 = i5a7508343b0758c2(cx, fp.wrapping_add(30208), v97, v100);
				v115 = (((fp as u64).wrapping_add(24576).wrapping_add(128u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				v116 = (words2(v113)[first(&v97) & 7] as u32);
				v117 = (words2(v114)[first(&v97) & 7] as u32);
				v118 = (((fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				i7406c5ff3066fb78(cx, fp.wrapping_add(30208), v97, v100, v112, v115, v112, v116, v117, v118, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4146ec7bfd5e267(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		iad9e486a0ca9127d(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v2, v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `layer_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic44e9f3850f530d0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = if109092ab923e012(cx, fp.wrapping_add(4608), v1, v10);
	(v15, v16, v17) = (v1, splat(v12 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v26 = clt_r(v16, v17);
				v27 = and_r(v15, v26);
				v28 = any(&v27);
				if v28 {
					v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v16, v17).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v33 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(6144), v27, v10, 0u32, v32, splat(0u32 as u32), 0u64);
					v36 = lt64s(v33, a1);
					v37 = and_r(v27, v36);
					v38 = bic_r(v27, v36);
					v40 = bsl_r(v37, add_r(v32, splat(1u32 as u32)), v16);
					v41 = bsl_r(v38, v32, v17);
					(v15, v16, v17) = (v27, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v20 = clt_r(v16, splat(v13 as u32));
			v21 = v20;
			v22 = and_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v44 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(6144), v22, v10, 0u32, v16, splat(0u32 as u32), 0u64);
				v47 = bsl_r(v22, eq64(v44, a1), v20);
				v50 = v47;
				break 'b9;
			} else {
				v50 = v20;
				break 'b9;
			}
		}
		v51 = v50;
		v52 = bic_r(v1, v51);
		return bsl_r(v52, splat(4294967295u32 as u32), v16);
	}
}

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic484e996b4852269(cx: Cx) {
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
	i228643846e6c837f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic48e7e5c31572bfd(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v97, v48, v101);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `member_serves`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4acd5676e2c5332(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 2]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64_o(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i93eae3c0eb9d9b26(cx, fp.wrapping_add(3584), v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `wv_hole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4b87de282d1d8fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v29: u32;
	let mut v31: bool;
	let mut v33: u32;
	v1 = k;
	v9 = a0.wrapping_add(324u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v11 as u32), a1), splat(0u32 as u32))));
	if ((0u32 < v10)) {
		v18 = 0u32;
		'l3: loop {
			'b6: {
				v19 = 4u32.wrapping_mul(v18);
				v20 = add_r(v15, splat(v19 as u32));
				v22 = add64(splat64(a0 as u64), cat_w(v20, R([vdupq_n_u32(0); 2])));
				if ((v18 == 0u32)) {
					v29 = 4294967295u32;
					break 'b6;
				} else {
					v29 = 0u32;
					break 'b6;
				}
			}
			{ let i = words2(v20); stj_u32(v1, splat(v29 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v31 = any(&v1);
			if v31 {
				v33 = v18.wrapping_add(1u32);
				if v31 {
					if ((v33 < v10)) {
						v18 = v33;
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

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4c41ecc2079b920(cx: Cx) {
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
	i22b66dc0775517c0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4cfe400523f72a5(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `ch_pv_empty`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4fb3eeb71c541bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b5: {
		v0 = k;
		v9 = ic3dad1ebbdbaa607(cx, fp.wrapping_add(10240), v0, a0, a1, a2, a3);
		v10 = cne_r(v9, splat(4294967295u32 as u32));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v17 = add64(a1, cat_w(add_r(v9, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
				v18 = lda_u32(v17, v12);
				v19 = ceq_r(v18, splat(1u32 as u32));
				v20 = v19;
				v21 = bic_r(v12, v20);
				v22 = any(&v21);
				if v22 {
					v27 = lda_u32(v17, v21);
					v29 = bsl_r(v21, ceq_r(v27, splat(2u32 as u32)), v19);
					v32 = v29;
					break 'b6;
				} else {
					v32 = v19;
					break 'b6;
				}
			}
			v33 = bsl_r(v12, v32, v10);
			v25 = v33;
			break 'b5;
		} else {
			v25 = v10;
			break 'b5;
		}
	}
	return v25;
}

/// `ch_shared`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic5273df67b4bc993(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	'b5: {
		v3 = k;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v3);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v3, v23);
			v25 = bic_r(v3, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(7936), 376);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(40192), 376);
					v35 = fla((fp as u64).wrapping_add(52224), 376);
					v36 = (l64(a0)[first(&v25) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(76800), v25, a0, v33);
						v44 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					} else {
						i7888dccf5d0f6cd9(cx, fp.wrapping_add(76800), v25, v36, v33);
						v48 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v25, 376);
				v52 = fla((fp as u64).wrapping_add(40496), 376);
				stj_u32(v25, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
				v54 = fla((fp as u64).wrapping_add(40472), 376);
				stj_u64(v25, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
				v56 = fla((fp as u64).wrapping_add(40456), 376);
				stj_u64(v25, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
				v58 = fla((fp as u64).wrapping_add(40464), 376);
				stj_u64(v25, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
				v60 = fla((fp as u64).wrapping_add(64512), 4);
				v62 = fla((fp as u64).wrapping_add(19968), 4);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(40192), &v25, 376);
				v65 = i71c83383526e9146(cx, fp.wrapping_add(33280), v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(if false { u32::MAX } else { 0 }), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = i577f513c44605e6f(cx, fp.wrapping_add(33280), v80, a0, v84, v68, splat(2u32 as u32));
									v86 = ne64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = i577f513c44605e6f(cx, fp.wrapping_add(33280), v88, a0, v92, v68, splat(5u32 as u32));
										v94 = fla((fp as u64).wrapping_add(32256), 8);
										v95 = i0de833dd0df06ca8(cx, fp.wrapping_add(33280), v88, a0, a1, v93, v94);
										v97 = bsl_r(v88, ceq_r(v95, splat(1u32 as u32)), v86);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v86;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v80, v101);
								v103 = fla((fp as u64).wrapping_add(32256), 8);
								v104 = ld64n((fp as u64).wrapping_add(32256) as u64);
								v107 = and_r(v100, eq64(v104, a4));
								v108 = and_r(v80, v107);
								v109 = bsl_r(v108, splat(if true { u32::MAX } else { 0 }), v69);
								v110 = orr_r(v70, v108);
								v111 = bic_r(v80, v110);
								v112 = any(&v111);
								if v112 {
									v114 = i71c83383526e9146(cx, fp.wrapping_add(33280), v111, v32);
									(v67, v68, v69, v70) = (v111, v114, v109, v110);
									continue 'l9;
								} else {
									(v73, v74) = (v110, v109);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i57d92c66121a71c0(cx, fp.wrapping_add(0), v3, v14, a1, a2, a3, a4);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ic_run_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic52ef80a04a656dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = id0cbf6dfa67cca4e(cx, fp.wrapping_add(1536), v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `cache_is_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic532d035a69ad3f8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic54da9da99f83c3b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(46592), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			ibe8b6f02b109bb1b(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(66560), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 4);
			i21153c6e1143428c(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(49664), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 4);
			i99e211817eeed7d0(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(72704), &v7, 104);
			i61aeb7e7cb91e7f0(cx, fp.wrapping_add(46592), v7, v130, v140, a30, a31, a27, v78);
			if958b902aa60eb85(cx, fp.wrapping_add(46592), v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic553769dd0e7d0d9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i2e2615314b313fd1(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i71022c63cae7c2f9(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wv_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic555b426f0e1275c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v2: R<2>;
	let mut v35: i64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: i64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v64: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: i64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: i64;
	let mut v89: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v109: u32;
	let mut v119: u32;
	let mut v128: u32;
	let mut v129: i64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v149: u32;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v174: u64;
	let mut v176: bool;
	let mut v179: i64;
	let mut v181: i64;
	let mut v184: u64;
	let mut v191: u32;
	let mut v192: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v35 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v45 = 320u32;
						break 'b10;
					} else {
						v45 = 324u32;
						break 'b10;
					}
				}
				v48 = (((v38.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
				v49 = (v48 as i64);
				v35 = v49;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v54 = iade9576311f3ab73(cx, fp.wrapping_add(3584), v2, a1, a4);
							v60 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v61 = (v60 as i64);
							v35 = v61;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v64 = (a3 == 0u32);
					if v64 {
						if ((a5 == 3u32)) {
							v69 = a1.wrapping_add(8u64);
							v70 = (((v69 as u64)) as *const u64).read_unaligned();
							v71 = a1.wrapping_add(40u64);
							v72 = (((v69 as u64)) as *const u64).read_unaligned();
							v73 = i4bb2053f56be0919(cx, fp.wrapping_add(2560), v2, v70, v71, v72, a4);
							v74 = (v73 as i64);
							v35 = v74;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v64 {
						if ((a5 == 4u32)) {
							v81 = a1.wrapping_add(8u64);
							v82 = (((v81 as u64)) as *const u64).read_unaligned();
							v83 = a1.wrapping_add(40u64);
							v84 = (((v81 as u64)) as *const u64).read_unaligned();
							v85 = i4e0774997453309d(cx, fp.wrapping_add(2560), v2, v82, v83, v84, a4);
							v86 = (v85 as i64);
							v35 = v86;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v89 = (a3 == 2u32);
						if v89 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						'b36: {
							v98 = a1.wrapping_add(8u64);
							v99 = (((v98 as u64)) as *const u64).read_unaligned();
							v100 = a1.wrapping_add(40u64);
							v101 = (((v98 as u64)) as *const u64).read_unaligned();
							v102 = i412384409a0fc0cd(cx, fp.wrapping_add(4096), v2, v99, v100, v101, a4);
							if ((v102 == 4294967295u32)) {
								v109 = 4294967295u32;
								break 'b36;
							} else {
								v109 = v102;
								break 'b36;
							}
						}
						if ((v109 == 4294967295u32)) {
							v112 = ((-1i64 as i32) as i64);
							v35 = v112;
							break 'b3;
						} else {
							v114 = (v109 as i64);
							v35 = v114;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v89 {
						if ((a5 == 2u32)) {
							v119 = iade9576311f3ab73(cx, fp.wrapping_add(3584), v2, a1, a4);
							v128 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v129 = (v128 as i64);
							v35 = v129;
							break 'b3;
						} else {
							break 'b39;
						}
					} else {
						break 'b39;
					}
				}
				'b46: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							'b51: {
								v137 = a1.wrapping_add(8u64);
								v138 = (((v137 as u64)) as *const u64).read_unaligned();
								v139 = a1.wrapping_add(40u64);
								v140 = (((v137 as u64)) as *const u64).read_unaligned();
								v141 = i412384409a0fc0cd(cx, fp.wrapping_add(4096), v2, v138, v139, v140, a4);
								if ((v141 == 4294967295u32)) {
									v149 = 4294967295u32;
									break 'b51;
								} else {
									v149 = v141;
									break 'b51;
								}
							}
							if ((v149 == 4294967295u32)) {
								v152 = ((-1i64 as i32) as i64);
								v35 = v152;
								break 'b3;
							} else {
								v154 = ide5b47a81d5d825d(cx, fp.wrapping_add(2560), v2, a1, v149, a4);
								v35 = v154;
								break 'b3;
							}
						} else {
							break 'b46;
						}
					} else {
						break 'b46;
					}
				}
				'b54: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v160 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v165 = (((v160.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as i64);
							v35 = v166;
							break 'b3;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b61: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v174 = (fp as u64).wrapping_add(1536);
							(((v174 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v176 = i35e84322e7bd24cd(cx, fp.wrapping_add(2560), v2, a1, a4, v174);
							if v176 {
								v181 = (((v174 as u64)) as *const i64).read_unaligned();
								v35 = v181;
								break 'b3;
							} else {
								v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v191 = (((v184.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 as i64);
								v35 = v192;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v179 = (a4 as i64);
				v35 = v179;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic5744ba8756d221f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		i278c83ea8c0cc2b5(cx, fp.wrapping_add(17408), v0, a0, a1, a2);
		v11 = (fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = if4d177b29973b08b(cx, fp.wrapping_add(17408), v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `phase_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic5749dd100e4ad20(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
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
	let mut v317: u64;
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
	let mut v315: u64;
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
	let mut v147: R<4>;
	let mut v151: R<4>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v183: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v260: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v271: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v282: u32;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v304: u64;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v310: R<2>;
	let mut v312: R<2>;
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
					v317 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v317 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v98, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
		v315 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words2(v42)[first(&v13) & 7] as u32);
		v79 = (words2(v77)[first(&v13) & 7] as u32);
		v80 = (words2(v48)[first(&v13) & 7] as u32);
		v81 = i2f39002207661505(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v315, v78, v79, v80);
		v82 = (words2(v45)[first(&v13) & 7] as u32);
		v83 = i3ecbba0e6eaf421c(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v13) & 7] as u32);
		v85 = i3ecbba0e6eaf421c(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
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
							i076be9ed149cb9ff(cx, fp.wrapping_add(26112), v126, a0, v130);
							v147 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						} else {
							ib456cca0e4dcbdbf(cx, fp.wrapping_add(26112), v126, v132, v130);
							v151 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						}
					}
					v155 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v156 = lda_u32(v122, v126);
					v157 = lda_u32(v122, v126);
					v158 = if7c502eb9662b5bd(cx, fp.wrapping_add(26112), v126, a0, v157);
					v160 = lda_u64_o(add64(v158, splat64(336u64 as u64)), v126);
					v161 = lo::<2, 4>(v160);
					v162 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v162, 1, v126, v155);
					v166 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v166, 1, v126, v156);
					v170 = add_r(v81, splat(144u32 as u32));
					v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v126, cat_w(v161, R([vdupq_n_u32(0); 2])));
					v175 = add_r(v81, splat(4u32 as u32));
					v177 = add64(splat64(a2 as u64), cat_w(v175, R([vdupq_n_u32(0); 2])));
					v178 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v175), 1);
					{ let i = words2(v175); stj_u32(v126, orr_r(v178, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 216);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					i9a10bee460ee146e(cx, fp.wrapping_add(26112), v93, a0);
					v183 = fla((fp as u64).wrapping_add(41984), 216);
					cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				} else {
					i1b68d08d2b79bcba(cx, fp.wrapping_add(26112), v93, v140);
					v187 = fla((fp as u64).wrapping_add(41984), 216);
					cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				}
			}
			'b22: {
				v190 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v191 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v192 = ic24ea3efbc9aef9f(cx, fp.wrapping_add(26112), v93, a2, a5, 1u32, v81, v191, true);
				v193 = ceq_r(v192, R([vdupq_n_u32(0); 2]));
				v194 = v193;
				v195 = bic_r(v93, v194);
				v196 = any(&v195);
				if v196 {
					v198 = ic24ea3efbc9aef9f(cx, fp.wrapping_add(26112), v195, a2, a5, 1u32, v83, 0u32, false);
					v200 = bsl_r(v195, ceq_r(v198, R([vdupq_n_u32(0); 2])), v193);
					v203 = v200;
					break 'b22;
				} else {
					v203 = v193;
					break 'b22;
				}
			}
			'b25: {
				v204 = v203;
				v205 = bic_r(v93, v204);
				v206 = any(&v205);
				if v206 {
					v208 = ic24ea3efbc9aef9f(cx, fp.wrapping_add(26112), v205, a2, a5, 1u32, v85, 0u32, false);
					v210 = bsl_r(v205, ceq_r(v208, R([vdupq_n_u32(0); 2])), v203);
					v213 = v210;
					break 'b25;
				} else {
					v213 = v203;
					break 'b25;
				}
			}
			v214 = v213;
			v215 = and_r(v93, v214);
			v216 = orr_r(v92, v215);
			v217 = bic_r(v93, v216);
			v218 = any(&v217);
			if v218 {
				'b30: {
					v220 = lda_u64(v39, v217);
					v222 = lda_u32_o(add64(v220, splat64(12u64 as u64)), v217);
					v223 = cne_r(v222, splat(0u32 as u32));
					v224 = ceq_r(v223, R([vdupq_n_u32(0); 2]));
					v225 = v224;
					v226 = and_r(v217, v225);
					v227 = any(&v226);
					if v227 {
						v230 = (words2(v48)[first(&v226) & 7] as u32);
						v231 = i8800125522d1f5a6(cx, fp.wrapping_add(26112), v226, a2, a5, 1u32, v81, v230);
						v233 = bsl_r(v226, ceq_r(v231, R([vdupq_n_u32(0); 2])), v224);
						v236 = v233;
						break 'b30;
					} else {
						v236 = v224;
						break 'b30;
					}
				}
				'b33: {
					v237 = v236;
					v238 = bic_r(v217, v237);
					v239 = any(&v238);
					if v239 {
						v241 = (words2(v49)[first(&v238) & 7] as u32);
						v242 = i8800125522d1f5a6(cx, fp.wrapping_add(26112), v238, a2, a5, 1u32, v85, v241);
						v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 2])), v236);
						v247 = v244;
						break 'b33;
					} else {
						v247 = v236;
						break 'b33;
					}
				}
				v248 = v247;
				v249 = and_r(v217, v248);
				v250 = orr_r(v216, v249);
				v251 = bic_r(v217, v250);
				v252 = any(&v251);
				if v252 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v260 = a2.wrapping_add(336u64);
						(((v260 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v251)] as u64));
						v263 = a2.wrapping_add(344u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v251)] as u64));
						v266 = a2.wrapping_add(352u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v251)] as u64));
						if v252 {
							v271 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v271 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v252 {
									v282 = v271.wrapping_add(4u32);
									if v252 {
										if ((v282 < 432u32)) {
											v271 = v282;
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
						v276 = v223;
						v277 = and_r(v251, v276);
						v278 = any(&v277);
						if v278 {
							v290 = (words2(v48)[first(&v277) & 7] as u32);
							v291 = if075a0d585cb5c80(cx, fp.wrapping_add(26112), v277, a0, a2, v290, a5);
							v293 = ceq_r(v291, splat(4294967295u32 as u32));
							v294 = and_r(v277, v293);
							v295 = orr_r(v250, v294);
							v296 = bic_r(v277, v295);
							v297 = any(&v296);
							if v297 {
								v304 = a2.wrapping_add(392u64);
								(((v304 as u64)) as *mut u64).write_unaligned((l64(cat_w(v291, R([vdupq_n_u32(0); 2])))[last(&v296)] as u64));
								v300 = v295;
								break 'b48;
							} else {
								v300 = v295;
								break 'b48;
							}
						} else {
							v300 = v250;
							break 'b48;
						}
					}
					v301 = bic_r(v251, v300);
					v302 = any(&v301);
					if v302 {
						v310 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v301);
						v312 = i4226138c877007b4(cx, fp.wrapping_add(26112), v301, a5, a4, cat_w(v310, R([vdupq_n_u32(0); 2])));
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

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic58635a6d7833663(cx: Cx) {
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
	ib7a03049a78f890f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

