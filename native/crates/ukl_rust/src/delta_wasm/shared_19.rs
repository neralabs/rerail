//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_xprobe`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i38f63a833508cdd6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: bool;
	let mut v116: u32;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(splat(v20 as u32), v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = i4c7506acf17ed8a3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = ide6d2579ea37a18d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v69, a0, a1, v20);
							v75 = bsl_r(v69, ceq_r(v73, R([vdupq_n_u32(0); 2])), v67);
							v78 = v75;
							break 'b9;
						} else {
							v78 = v67;
							break 'b9;
						}
					}
					'b14: {
						v79 = v78;
						v80 = and_r(v62, v79);
						v81 = bic_r(v62, v80);
						v82 = any(&v81);
						if v82 {
							'b15: {
								v85 = ceq_r(v21, splat(0u32 as u32));
								v86 = and_r(v81, v85);
								v87 = bic_r(v81, v85);
								v88 = any(&v86);
								if v88 {
									v97 = bsl_r(v86, v66, v22);
									v98 = i7c53e8cceafcb64e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v86, a0, a1, v20);
									v99 = bsl_w(v86, v98, v23);
									(v102, v103) = (v97, v99);
									break 'b15;
								} else {
									(v102, v103) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v104 = any(&v87);
								if v104 {
									v106 = bsl_r(v87, v66, v24);
									v107 = i7c53e8cceafcb64e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v87, a0, a1, v20);
									v108 = bsl_w(v87, v107, v25);
									(v111, v112) = (v106, v108);
									break 'b20;
								} else {
									(v111, v112) = (v24, v25);
									break 'b20;
								}
							}
							v114 = bsl_r(v81, add_r(v21, splat(1u32 as u32)), v21);
							(v91, v92, v93, v94, v95) = (v114, v102, v103, v111, v112);
							break 'b14;
						} else {
							(v91, v92, v93, v94, v95) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v116 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v116, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v91, v92, v94, v93, v95);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla((cx.fp as u64).wrapping_add(11264), 368);
		v34 = fla((cx.fp as u64).wrapping_add(23040), 368);
		i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
		v36 = fla((cx.fp as u64).wrapping_add(64512), 368);
		cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v39 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words2(iota(0)); stj_u32(v2, v28, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 2]));
		{ let i = words2(iota(0)); stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v31, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v32, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v51 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i397b1db4d8437467(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i364ee4a9673ab041(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i6107bf1be1bcb259(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `perm_span`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i398580042e012710(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = id63a804b9ae683d2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i39e415bfa715c526(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `wv_proposer`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a0a1f15ec950ca0(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v97: R<4>;
	let mut v101: R<4>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v115: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v176: u32;
	'b3: {
		v0 = k;
		v20 = i373b168c1cdf6109(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, a0, a1);
		sta_u32(a2, v0, v20);
		sta_u32(a3, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v30 = R(core::array::from_fn(|r| vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
		v31 = lda_u64(v23, v0);
		v34 = lda_u32(add64(v31, cat_w(a1, R([vdupq_n_u32(0); 2]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = ic152f5dccbd28a18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v39, a0, a1);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((cx.fp as u64).wrapping_add(10752), 288);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v49);
				v60 = add64(a0, splat64(208u64 as u64));
				v61 = lda_u64(v23, v49);
				v65 = lda_u32(add64(v61, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v49);
				v66 = fla((cx.fp as u64).wrapping_add(19968), 288);
				v67 = (l64(a0)[first(&v49) & 7] as u64);
				v69 = eq64(a0, splat64(v67 as u64));
				v70 = bic_r(v49, v69);
				v71 = (l64(v53)[first(&v49) & 7] as u64);
				v73 = eq64(v53, splat64(v71 as u64));
				v74 = bic_r(v49, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v49) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v49, v78);
				v80 = orr_r(v75, v79);
				v81 = (l64(v57)[first(&v49) & 7] as u64);
				v83 = eq64(v57, splat64(v81 as u64));
				v84 = bic_r(v49, v83);
				v85 = orr_r(v80, v84);
				v86 = (l64(v60)[first(&v49) & 7] as u64);
				v88 = eq64(v60, splat64(v86 as u64));
				v89 = bic_r(v49, v88);
				v90 = orr_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					iea63e1b9cec109b5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v49, a0, v53, v55, v57, v59, v60, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v97 = fla((cx.fp as u64).wrapping_add(49664), 288);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				} else {
					ifa7c731a43dc70a0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v49, v67, v71, v76, v81, v59, v86, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v101 = fla((cx.fp as u64).wrapping_add(49664), 288);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(19968), &v49, 288);
			(v106, v107, v108, v109) = (v49, 0u32, a1, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v110 = any(&v106);
					if v110 {
						'b16: {
							v115 = (v107 < 8u32);
							if v115 {
								v120 = bsl_r(v106, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))))), splat(0u32 as u32)), splat(if v115 { u32::MAX } else { 0 }));
								v123 = v120;
								break 'b16;
							} else {
								v123 = splat(if v115 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v124 = v123;
						v125 = and_r(v106, v124);
						v126 = any(&v125);
						if v126 {
							'b21: {
								v128 = lda_u64(v23, v125);
								v132 = lda_u32(add64(v128, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v137 = bsl_r(v125, add_r(v108, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v132)))), v108);
								v140 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v141 = v140;
								v142 = bic_r(v125, v141);
								v143 = any(&v142);
								if v143 {
									v146 = ic152f5dccbd28a18(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v142, a0, v137);
									v147 = bsl_r(v142, v146, v140);
									v150 = v147;
									break 'b21;
								} else {
									v150 = v140;
									break 'b21;
								}
							}
							'b26: {
								v151 = v150;
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v152);
								v154 = bic_r(v153, v48);
								v155 = any(&v154);
								if v155 {
									v157 = lda_u32(a3, v154);
									sta_u32(a3, v154, add_r(v157, splat(1u32 as u32)));
									v160 = i373b168c1cdf6109(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v154, v52, v137);
									v161 = lda_u32(a2, v154);
									v163 = clt_r(v160, v161);
									v164 = and_r(v154, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(a2, v164, v160);
										v173 = bsl_r(v164, v137, v109);
										v168 = v173;
										break 'b26;
									} else {
										v168 = v109;
										break 'b26;
									}
								} else {
									v168 = v109;
									break 'b26;
								}
							}
							v169 = bic_r(v125, v48);
							v170 = any(&v169);
							if v170 {
								v176 = v107.wrapping_add(1u32);
								(v106, v107, v108, v109) = (v169, v176, v137, v168);
								continue 'l10;
							} else {
								v112 = v168;
								break 'b15;
							}
						} else {
							v112 = v109;
							break 'b15;
						}
					} else {
						v112 = v109;
						break 'b15;
					}
				}
				v113 = bsl_r(v49, v112, splat(4294967295u32 as u32));
				v94 = v113;
				break 'b8;
			}
		} else {
			v94 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v94;
}

/// `text_ok`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a19e397a5cfcdb2(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(768), 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v12, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = i499b887ce277fa2f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a62d103e01b4354(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
	v21 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v18), 1);
	v23 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v21)));
	v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
	v29 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v26), 1);
	v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
	v35 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v32), 1);
	v37 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v35)));
	v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
	v43 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v40), 1);
	v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
	v49 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v46), 1);
	v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
	v55 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v52), 1);
	v57 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words2(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	ic2440c71df356882(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `enc_sizes`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a8cfc5ae7fd9d56(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: i64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: i64;
	let mut v36: u32;
	let mut v38: i64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: bool;
	let mut v49: bool;
	let mut v47: bool;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: bool;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: i64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: i64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v90: i64;
	let mut v91: u64;
	let mut v96: u64;
	let mut v99: u64;
	let mut v101: i64;
	let mut v102: i64;
	let mut v104: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: u64;
	let mut v154: bool;
	let mut v156: u64;
	let mut v166: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v164: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v180: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v178: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v192: u64;
	let mut v193: u64;
	let mut v198: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: u64;
	let mut v250: u64;
	'b3: {
		v9 = k;
		v27 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0 as u64)) as *const i64).read_unaligned();
		v30 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v31 = a0.wrapping_add(40u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v36 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v40 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 88);
		v43 = (cx.fp as u64).wrapping_add(3160);
		v44 = (v27 == 0u32);
		if v44 {
			v49 = v44;
			break 'b3;
		} else {
			v47 = (v28 == v30);
			v49 = v47;
			break 'b3;
		}
	}
	'b6: {
		(((v43 as u64)) as *mut u8).write_unaligned((v49 as u8));
		v51 = v41.wrapping_add(96u64);
		if v44 {
			v55 = (0i64 as i64);
			break 'b6;
		} else {
			v55 = v28;
			break 'b6;
		}
	}
	v56 = (cx.fp as u64).wrapping_add(11008);
	id65f9b1e20fb02d6(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v27, v55);
	v58 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 64);
	v61 = ((((v43 as u64)) as *const u8).read_unaligned() != 0);
	if v61 {
		v63 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v41 as u64) as *const u8, (v63 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v66 = a0.wrapping_add(56u64);
			v67 = (cx.fp as u64).wrapping_add(23552);
			core::ptr::copy((v66 as u64) as *const u8, (v67 as u64) as *mut u8, 16);
			v69 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v31 as u64) as *const u8, (v69 as u64) as *mut u8, 16);
			v71 = (((v67 as u64)) as *const u64).read_unaligned();
			v72 = (((v69 as u64)) as *const u64).read_unaligned();
			v73 = v71.wrapping_sub(v72);
			v74 = (cx.fp as u64).wrapping_add(23560);
			v75 = (((v74 as u64)) as *const i64).read_unaligned();
			v76 = (v75 as u64);
			v77 = (cx.fp as u64).wrapping_add(24072);
			v78 = (((v77 as u64)) as *const i64).read_unaligned();
			v80 = v76.wrapping_sub(((v78 as u64)));
			v81 = (((v67 as u64)) as *const u64).read_unaligned();
			v82 = (((v69 as u64)) as *const u64).read_unaligned();
			if ((v81 < v82)) {
				v87 = 1u32;
				break 'b11;
			} else {
				v87 = 0u32;
				break 'b11;
			}
		}
		'b16: {
			v90 = (v80.wrapping_sub(((v87 as u64))) as i64);
			v91 = (cx.fp as u64).wrapping_add(25088);
			(((v91.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v73);
			(((v91.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v90);
			v96 = (cx.fp as u64).wrapping_add(13824);
			core::ptr::copy((v91 as u64) as *const u8, (v96 as u64) as *mut u8, 16);
			v99 = (((v96.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v101 = (((v96.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v102 = (v32 as i64);
			v104 = (v102.wrapping_shr((63i64 as i64) as u32) == v34);
			v105 = (cx.fp as u64).wrapping_add(3304);
			v106 = (!0u64);
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (cx.fp as u64).wrapping_add(3248);
			(((v108 as u64)) as *mut u32).write_unaligned(64u32);
			v110 = (cx.fp as u64).wrapping_add(3256);
			(((v110 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			if ((v101 == (0i64 as i64))) {
				if v104 {
					v116 = (v99.leading_zeros() as u64);
					(((v108 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v116 as u32))));
					v120 = (v27 as u64);
					v121 = (((v108 as u64)) as *const u32).read_unaligned();
					(((v105 as u64)) as *mut u64).write_unaligned(v120.wrapping_mul(((v121 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
					(((v110 as u64)) as *mut i64).write_unaligned(v102);
					break 'b16;
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b19: {
			v131 = (cx.fp as u64).wrapping_add(3232);
			v132 = (v30 as u64);
			v133 = (v28 as u64);
			v135 = (v132.wrapping_sub(v133).leading_zeros() as u64);
			(((v131 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v135 as u32))));
			v139 = (cx.fp as u64).wrapping_add(3264);
			v140 = (v27 as u64);
			v141 = (((v131 as u64)) as *const u32).read_unaligned();
			(((v139 as u64)) as *mut u64).write_unaligned(v140.wrapping_mul(((v141 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v148 = (cx.fp as u64).wrapping_add(3236);
			v149 = (v140.leading_zeros() as u64);
			(((v148 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v149 as u32))));
			v153 = (cx.fp as u64).wrapping_add(3272);
			v154 = (v36 > a1);
			if v154 {
				v156 = v106.checked_div(4u64).unwrap_or(0);
				v166 = v156;
				break 'b19;
			} else {
				v158 = (v36 as u64);
				v159 = (((v131 as u64)) as *const u32).read_unaligned();
				v164 = v158.wrapping_mul(((v159 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v166 = v164;
				break 'b19;
			}
		}
		'b22: {
			(((v153 as u64)) as *mut u64).write_unaligned(v166);
			v168 = (cx.fp as u64).wrapping_add(3280);
			if v154 {
				v170 = v106.checked_div(4u64).unwrap_or(0);
				v180 = v170;
				break 'b22;
			} else {
				v172 = (v36 as u64);
				v173 = (((v148 as u64)) as *const u32).read_unaligned();
				v178 = v172.wrapping_mul(((v173 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v180 = v178;
				break 'b22;
			}
		}
		'b25: {
			(((v168 as u64)) as *mut u64).write_unaligned(v180);
			v184 = v27.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v185 = (cx.fp as u64).wrapping_add(3240);
			v188 = ((((v38 as u64)).wrapping_sub(v133)).leading_zeros() as u64);
			(((v185 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v188 as u32))));
			v192 = (cx.fp as u64).wrapping_add(3244);
			v193 = (v40.leading_zeros() as u64);
			(((v192 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v193 as u32)))));
			v198 = (cx.fp as u64).wrapping_add(3288);
			(((v198 as u64)) as *mut u64).write_unaligned(v40.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v202 = (cx.fp as u64).wrapping_add(3296);
			v203 = (v184 as u64);
			v204 = (((v185 as u64)) as *const u32).read_unaligned();
			v209 = v203.wrapping_mul(((v204 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v210 = (((v192 as u64)) as *const u32).read_unaligned();
			(((v202 as u64)) as *mut u64).write_unaligned(v209.wrapping_add(v203.wrapping_mul(((v210 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v218 = (((v139 as u64)) as *const u64).read_unaligned();
			v219 = (((v153 as u64)) as *const u64).read_unaligned();
			v220 = (((v168 as u64)) as *const u64).read_unaligned();
			if ((v219.wrapping_add(v220) < v218)) {
				v224 = (((v153 as u64)) as *const u64).read_unaligned();
				v225 = (((v168 as u64)) as *const u64).read_unaligned();
				v226 = v224.wrapping_add(v225);
				v229 = v226;
				break 'b25;
			} else {
				v229 = v218;
				break 'b25;
			}
		}
		'b28: {
			v230 = (((v105 as u64)) as *const u64).read_unaligned();
			if ((v230 < v229)) {
				v233 = (((v105 as u64)) as *const u64).read_unaligned();
				v236 = v233;
				break 'b28;
			} else {
				v236 = v229;
				break 'b28;
			}
		}
		'b31: {
			v237 = (((v198 as u64)) as *const u64).read_unaligned();
			v238 = (((v202 as u64)) as *const u64).read_unaligned();
			if ((v237.wrapping_add(v238) < v236)) {
				v242 = (((v198 as u64)) as *const u64).read_unaligned();
				v243 = (((v202 as u64)) as *const u64).read_unaligned();
				v244 = v242.wrapping_add(v243);
				v247 = v244;
				break 'b31;
			} else {
				v247 = v236;
				break 'b31;
			}
		}
		v248 = (cx.fp as u64).wrapping_add(3312);
		(((v248 as u64)) as *mut u64).write_unaligned(v247);
		v250 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v41 as u64) as *const u8, (v250 as u64) as *mut u8, 248);
		return ;
	}
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a9186cb2825c9ed(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i889f5fd914ad9e0a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3b0d8e2600dc7639(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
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
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i81444db4c39c0ee1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i84b44fb37cc81e53(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i100f27637a0622ba(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `layer_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3b9f05437226a941(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ib7887183708c5c04(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i33948733b07ce3ff(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = id58a307e0b69a494(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `seq_b`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3bbb605e3a3a805a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v47, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3c21c5c97f9ef1af(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: u64;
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
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_gone`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3c5ea1f730ca82fb(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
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
		v23 = lda_u32(add64(v17, splat64(28u64 as u64)), v2);
		v25 = cne_r(v23, splat(0u32 as u32));
		v26 = bic_r(v2, v25);
		v27 = bsl_r(v26, v19, v21);
		v32 = lda_u32(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v32);
		v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 2]))), v2);
		v41 = fla((cx.fp as u64).wrapping_add(10496), 24);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			ia9b5a14a1a53ab54(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v40);
			v49 = fla((cx.fp as u64).wrapping_add(15360), 24);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		} else {
			ic4f563258536c538(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(15360), 24);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		}
	}
	v57 = ld_u32(((cx.fp as u64).wrapping_add(10496).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(10496).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v61 = ld_u32(((cx.fp as u64).wrapping_add(10496).wrapping_add(20u64)) as *const u8, iota(0), 24);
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
		v73 = i30f4444ee16ed935(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v66, a0, a1, v57);
		v74 = add_r(v71, splat(40u32 as u32));
		v76 = id8e2f51787260abc(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v66, a2, v74, v72, 0u32, v73);
		v77 = lda_u64(v69, v66);
		v78 = lo::<2, 4>(v77);
		v79 = lda_u64(a1, v66);
		v81 = lda_u32(add64(a1, splat64(44u64 as u64)), v66);
		v85 = lda_u32(add64(v79, cat_w(add_r(v81, v36), R([vdupq_n_u32(0); 2]))), v66);
		v86 = add_r(v78, splat(40u32 as u32));
		v88 = id8e2f51787260abc(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v66, a2, v86, v72, 1u32, cat_w(v85, R([vdupq_n_u32(0); 2])));
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cd8e055e8cd39dd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cecde7d11481e7d(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i90b7240d1e599a2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3d21aadfac87144f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: u64;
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
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3d7c9698aadebf6a(cx: Cx) {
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
	i00f24337d5b2621a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3dad4e6ff65c83e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<4>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: u64;
	let mut v138: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7680);
	v48 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v56, 176);
				v64 = (l64(v62)[first(&v56) & 7] as u64);
				v65 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v56, v64);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v56, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v56, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v56, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v56, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 8], &v108, 176);
								v137 = (l64(v135)[first(&v108) & 7] as u64);
								v138 = id6ef84928ce932ee(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v137, v134);
								v141 = v138;
								break 'b25;
							} else {
								v141 = v41;
								break 'b25;
							}
						}
						v143 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v141 as u32)))[first(&v56) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, v85, a3, v143);
						if v57 {
							v146 = v78.wrapping_add(1u32);
							if v57 {
								if ((v146 < v44)) {
									v78 = v146;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_single`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3dbb8b512584a65d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v36: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v134: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v18 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v19 = i6b2076764096d3b3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v3, v19, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v21);
			if v31 {
				v40 = cne_r(v22, splat(4294967295u32 as u32));
				v41 = and_r(v21, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v18, v22);
						v46 = fla((cx.fp as u64).wrapping_add(24832), 80);
						i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v45);
						v48 = fla((cx.fp as u64).wrapping_add(36864), 80);
						cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(36864), &v41, 80);
						v50 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, v46, v22, splat(2u32 as u32));
						v51 = bsl_w(v41, v50, v23);
						v52 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v18, v22);
						i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, a0, v52);
						cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(36864), &v41, 80);
						v55 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v41, v46, v22, splat(3u32 as u32));
						v56 = bsl_w(v41, v55, v24);
						v57 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v25);
						v58 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, v18, v22);
						v59 = fla((cx.fp as u64).wrapping_add(17152), 80);
						i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, v58);
						v61 = fla((cx.fp as u64).wrapping_add(29184), 80);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v41, 80);
						v63 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, v59, v22, splat(4u32 as u32));
						v64 = i2771717c9633c105(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v41, a1, v63);
						v65 = v64;
						v66 = and_r(v41, v65);
						v67 = bic_r(v41, v66);
						v68 = bic_r(v67, v26);
						v69 = any(&v68);
						if v69 {
							v72 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v18, v22);
							i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, a0, v72);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v68, 80);
							v75 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v68, v59, v22, splat(5u32 as u32));
							v76 = i4ff9b9c4ba5e93f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a0, a2, a3, v51, v56);
							v77 = i5e4e180ccef886ff(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a1, v75, v76);
							v79 = ceq_r(v77, splat(4294967295u32 as u32));
							v80 = and_r(v68, v79);
							v81 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v27);
							v82 = orr_r(v26, v80);
							v83 = bic_r(v68, v66);
							v84 = bic_r(v83, v82);
							v85 = any(&v84);
							if v85 {
								v96 = i4c1c5e10838e81a8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, a0, a2, a3, v51, v56, (0i64 as i64));
								v98 = ceq_r(v96, splat(4294967295u32 as u32));
								v99 = and_r(v84, v98);
								v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v81);
								v101 = orr_r(v82, v99);
								v102 = bic_r(v84, v66);
								v103 = bic_r(v102, v101);
								v104 = any(&v103);
								if v104 {
									v107 = cat_w(v96, R([vdupq_n_u32(0); 2]));
									v108 = fla((cx.fp as u64).wrapping_add(9728), 8);
									v109 = i55a1ca17e7b5732e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v103, splat64(a0 as u64), a2, v107, v108);
									v111 = cne_r(v109, splat(1u32 as u32));
									v112 = and_r(v103, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v100);
									v114 = orr_r(v101, v112);
									v115 = bic_r(v103, v66);
									v116 = bic_r(v115, v114);
									v117 = v28;
									v118 = and_r(v116, v117);
									v119 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v122 = and_r(v28, ne64(v29, v119));
									v123 = and_r(v116, v122);
									v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v113);
									v125 = orr_r(v114, v123);
									v126 = bic_r(v116, v66);
									v127 = bic_r(v126, v125);
									v128 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v30);
									v129 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v28);
									v130 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v131 = bsl_w(v127, v130, v29);
									(v88, v89, v90, v91, v92) = (v125, v124, v129, v131, v128);
									break 'b11;
								} else {
									(v88, v89, v90, v91, v92) = (v101, v100, v28, v29, v30);
									break 'b11;
								}
							} else {
								(v88, v89, v90, v91, v92) = (v82, v81, v28, v29, v30);
								break 'b11;
							}
						} else {
							(v88, v89, v90, v91, v92) = (v26, v27, v28, v29, v30);
							break 'b11;
						}
					}
					v93 = bic_r(v41, v88);
					v94 = any(&v93);
					if v94 {
						v134 = i7a8eaabf0c7dce4d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v93, a0, a2, a3, v57, v51, v56);
						(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v93, v134, v51, v56, v57, v88, v89, v90, v91, v92);
						continue 'l1;
					} else {
						(v33, v34, v35) = (v88, v92, v89);
						break 'b6;
					}
				} else {
					(v33, v34, v35) = (v26, v30, v27);
					break 'b6;
				}
			} else {
				(v33, v34, v35) = (v26, v30, v27);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v33);
		return bsl_r(v36, v34, v35);
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3df3335a28dd8138(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v30: u32;
	let mut v31: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
			v21 = (v19.wrapping_shr(32u64 as u32) as u32);
			v23 = i0b9201c704cdb154(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, ((v19 as u32)), 0u32, 1u32, a3);
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v1, v25);
			v28 = i18b5a91e506f9609(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, bsl_r(v26, v23, splat(1u32 as u32)));
			v33 = v28;
			break 'b3;
		} else {
			v30 = i2e02b9bbbc8d9ff5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v31 = i121fdb7be61f6581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v30);
			v33 = splat(v31 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e4e459e95137c2d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = i34dfa6362e029765(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

/// `phase_segments`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e5340a72fda8ced(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v136: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v29);
			v45 = i7954cfc980257b9e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v94);
									v115 = i7954cfc980257b9e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v100);
						v129 = i628ed192da0aeadf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v136 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v132, v136, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v139 = lda_u64(a1, v81);
					{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v144 = lda_u64(a1, v66);
			v146 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v150 = add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
			v151 = v77;
			v152 = bic_r(v66, v151);
			v153 = v78;
			v154 = bic_r(v152, v153);
			sta_u32(v150, v66, bsl_r(v152, bsl_r(v154, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e64643060ba5488(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e8a143df06b452e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i0e39264f8bd12528(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i7e37d714eba3dd51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i0e39264f8bd12528(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = i7e37d714eba3dd51(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 2]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<2, 4>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<2, 4>(cat_w(v43, R([vdupq_n_u32(0); 2]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i31aa70cc8c014511(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `k0_regex`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3ee79340417ba72a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: R<2>, a5: R<4>, a6: bool, a7: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v17: u32;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v73: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: i64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: i64;
	let mut v60: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: i64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: i64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v159: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v161: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: u64;
	let mut v193: R<4>;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v224: R<2>;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v227: bool;
	let mut v301: u32;
	let mut v235: bool;
	let mut v229: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v291: i64;
	let mut v292: i64;
	let mut v293: R<4>;
	let mut v294: i64;
	let mut v296: R<4>;
	let mut v247: u64;
	let mut v248: u64;
	let mut v249: u64;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: u64;
	let mut v264: u64;
	let mut v269: u32;
	let mut v270: i64;
	let mut v271: u64;
	let mut v276: u32;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v287: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v35 = i272337bb7e0d28e3(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v2, a0, a4, 30u32);
		v37 = cne_r(v35, splat(4294967295u32 as u32));
		v38 = and_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v41 = a0.wrapping_add(8u64);
			v42 = (((v41 as u64)) as *const u64).read_unaligned();
			v43 = a0.wrapping_add(40u64);
			v44 = (((v41 as u64)) as *const u64).read_unaligned();
			v45 = if67b5bc49c732c41(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v38, v42, v43, v44, v35);
			(v69, v70, v71, v72) = (v38, v45, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v73 = any(&v69);
				if v73 {
					v76 = cne_r(v70, splat(4294967295u32 as u32));
					v77 = and_r(v69, v76);
					v78 = any(&v77);
					if v78 {
						v81 = i04849021f6ae036f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v77, a0, v70);
						v82 = v81;
						v83 = and_r(v77, v82);
						v85 = ceq_r(v71, splat(0u32 as u32));
						v86 = and_r(v83, v85);
						v87 = bsl_r(v86, v70, v72);
						v89 = bsl_r(v83, add_r(v71, splat(1u32 as u32)), v71);
						if v78 {
							v92 = (((v41 as u64)) as *const u64).read_unaligned();
							v93 = (((v41 as u64)) as *const u64).read_unaligned();
							v94 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v77, v92, v43, v93, v70);
							v95 = (((v41 as u64)) as *const u64).read_unaligned();
							v96 = (((v41 as u64)) as *const u64).read_unaligned();
							v97 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v77, v95, v43, v96, v35);
							v99 = clt_r(v94, v97);
							v100 = bic_r(v77, v99);
							v101 = bsl_r(v100, splat(4294967295u32 as u32), v94);
							(v69, v70, v71, v72) = (v77, v101, v89, v87);
							continue 'l3;
						} else {
							(v48, v49) = (v89, v87);
							break 'b4;
						}
					} else {
						(v48, v49) = (v71, v72);
						break 'b4;
					}
				} else {
					(v48, v49) = (v71, v72);
					break 'b4;
				}
			}
		} else {
			(v48, v49) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v50 = ne64(a5, splat64((0i64 as i64) as u64));
		v51 = v50;
		v52 = and_r(v2, v51);
		v54 = (((base_on(&v52, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v55 = eq64(a5, splat64(v54 as u64));
		v56 = v55;
		v57 = bic_r(v52, v56);
		v58 = a0.wrapping_add(256u64);
		v59 = (((base_on(&v57, (v58 as u64)) as u64)) as *const i64).read_unaligned();
		v60 = eq64(a5, splat64(v59 as u64));
		v65 = and_r(v50, orr_r(v55, and_r(v60, ceq_r(v48, splat(3u32 as u32)))));
		v66 = and_r(v2, v65);
		v67 = any(&v66);
		if v67 {
			(((a7 as u64)) as *mut u32).write_unaligned((words2(a4)[last(&v66)] as u32));
			(v107, v108) = (v66, 19u32);
			break 'b11;
		} else {
			(v107, v108) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v109 = bic_r(v2, v107);
		v110 = any(&v109);
		if v110 {
			'b19: {
				v112 = ceq_r(v49, splat(4294967295u32 as u32));
				v113 = v112;
				v114 = bic_r(v109, v113);
				v115 = any(&v114);
				if v115 {
					v120 = fla((cx.fp as u64).wrapping_add(3072), 24);
					v121 = i2bacd24b4b731e73(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v114, splat64(a0 as u64), v49, v120);
					v123 = bsl_r(v114, ceq_r(v121, R([vdupq_n_u32(0); 2])), v112);
					v126 = v123;
					break 'b19;
				} else {
					v126 = v112;
					break 'b19;
				}
			}
			v128 = orr_r(v126, splat(if ((!a6)) { u32::MAX } else { 0 }));
			v130 = orr_r(v128, eq64(a5, splat64((0i64 as i64) as u64)));
			v131 = v130;
			v132 = bic_r(v109, v131);
			v134 = (((base_on(&v132, (a0.wrapping_add(248u64) as u64)) as u64)) as *const i64).read_unaligned();
			v135 = ne64(a5, splat64(v134 as u64));
			v136 = v135;
			v137 = and_r(v132, v136);
			v138 = (((base_on(&v137, (v58 as u64)) as u64)) as *const i64).read_unaligned();
			v142 = orr_r(v130, and_r(v135, ne64(a5, splat64(v138 as u64))));
			v143 = and_r(v109, v142);
			v144 = bsl_r(v143, splat(4294967295u32 as u32), splat(v108 as u32));
			v145 = orr_r(v107, v143);
			v146 = bic_r(v109, v145);
			v147 = any(&v146);
			if v147 {
				v149 = a0.wrapping_add(8u64);
				v150 = (((v149 as u64)) as *const u64).read_unaligned();
				v151 = a0.wrapping_add(40u64);
				v152 = (((v149 as u64)) as *const u64).read_unaligned();
				v153 = i3df3335a28dd8138(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v146, v150, v151, v152, a2);
				v154 = a2.wrapping_add(1u32);
				(v157, v158) = (v146, v154);
				'l22: loop {
					'b27: {
						v159 = any(&v157);
						if v159 {
							v164 = clt_r(splat(v158 as u32), v153);
							v165 = and_r(v157, v164);
							v166 = any(&v165);
							if v166 {
								'b32: {
									v169 = a0.wrapping_add(24u64);
									v170 = (((v169 as u64)) as *const u64).read_unaligned();
									v171 = (((v149 as u64)) as *const u64).read_unaligned();
									v172 = (((v149 as u64)) as *const u64).read_unaligned();
									v173 = i91970226590bf0dd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v165, v171, v151, v172, v158);
									v175 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v173));
									v178 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v165, v175), 1);
									v181 = cne_r(and_r(v178, splat(65535u32 as u32)), splat(42u32 as u32));
									v182 = and_r(v165, v181);
									v183 = bic_r(v165, v182);
									v184 = bic_r(v183, v145);
									v185 = any(&v184);
									if v185 {
										v188 = fla((cx.fp as u64).wrapping_add(3072), 24);
										v189 = fla((cx.fp as u64).wrapping_add(7168), 24);
										zrob((cx.fp as u64).wrapping_add(7168), &v184, 24);
										v191 = (((a0 as u64)) as *const u64).read_unaligned();
										{ let i = words2(iota(0)); stj_u64(v184, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v193 = fla((cx.fp as u64).wrapping_add(7176), 24);
										v194 = (((v149 as u64)) as *const u64).read_unaligned();
										v195 = (((v149 as u64)) as *const u64).read_unaligned();
										v196 = i890f450c1243fc51(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, v194, v151, v195, v158);
										{ let i = words2(iota(0)); stj_u32(v184, v196, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v198 = fla((cx.fp as u64).wrapping_add(7180), 24);
										v199 = (((v149 as u64)) as *const u64).read_unaligned();
										v200 = (((v149 as u64)) as *const u64).read_unaligned();
										v201 = i2f18a76b96e5e779(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, v199, v151, v200, v158);
										{ let i = words2(iota(0)); stj_u32(v184, v201, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v203 = fla((cx.fp as u64).wrapping_add(7184), 24);
										{ let i = words2(iota(0)); stj_u8(v184, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v205 = fla((cx.fp as u64).wrapping_add(8192), 24);
										cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7168), &v184, 24);
										v207 = fla((cx.fp as u64).wrapping_add(4608), 24);
										cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(8192), &v184, 24);
										v209 = i1e2212c6f7fcac9a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v184, v188, v207);
										v211 = ceq_r(v209, splat(4294967295u32 as u32));
										v212 = and_r(v184, v211);
										v213 = orr_r(v182, v212);
										v214 = bic_r(v184, v213);
										v215 = bic_r(v214, v145);
										v216 = any(&v215);
										if v216 {
											(v224, v225, v226) = (v215, v154, splat(if false { u32::MAX } else { 0 }));
											'l33: loop {
												'b40: {
													v227 = any(&v224);
													if v227 {
														'b41: {
															v235 = (v225 < v158);
															if v235 {
																v239 = bsl_r(v224, ceq_r(v226, R([vdupq_n_u32(0); 2])), splat(if v235 { u32::MAX } else { 0 }));
																v242 = v239;
																break 'b41;
															} else {
																v242 = splat(if v235 { u32::MAX } else { 0 });
																break 'b41;
															}
														}
														v243 = v242;
														v244 = and_r(v224, v243);
														v245 = any(&v244);
														if v245 {
															'b48: {
																v247 = (((v169 as u64)) as *const u64).read_unaligned();
																v248 = (((v149 as u64)) as *const u64).read_unaligned();
																v249 = (((v149 as u64)) as *const u64).read_unaligned();
																v250 = i91970226590bf0dd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v244, v248, v151, v249, v225);
																v252 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v250));
																v255 = ld_u32((0u64.wrapping_add((v247 as u64))) as *const u8, ix_on(v244, v252), 1);
																v257 = ceq_r(and_r(v255, splat(65535u32 as u32)), splat(42u32 as u32));
																v258 = v257;
																v259 = and_r(v244, v258);
																v260 = any(&v259);
																if v260 {
																	v263 = a0.wrapping_add(16u64);
																	v264 = (((v263 as u64)) as *const u64).read_unaligned();
																	v269 = (((v264.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v225)) as u64))) as u64)) as *const u32).read_unaligned();
																	v270 = (v269 as i64);
																	v271 = (((v263 as u64)) as *const u64).read_unaligned();
																	v276 = (((v271.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v158)) as u64))) as u64)) as *const u32).read_unaligned();
																	v279 = bsl_r(v259, splat(if ((v270 == ((v276 as i64)))) { u32::MAX } else { 0 }), v257);
																	v282 = v279;
																	break 'b48;
																} else {
																	v282 = v257;
																	break 'b48;
																}
															}
															v283 = bsl_r(v244, v282, v226);
															v284 = bic_r(v244, v145);
															v285 = any(&v284);
															if v285 {
																v287 = v225.wrapping_add(1u32);
																(v224, v225, v226) = (v284, v287, v283);
																continue 'l33;
															} else {
																v229 = v283;
																break 'b40;
															}
														} else {
															v229 = v226;
															break 'b40;
														}
													} else {
														v229 = v226;
														break 'b40;
													}
												}
												v231 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
												v232 = and_r(v215, v231);
												v233 = any(&v232);
												if v233 {
													v291 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
													v292 = (a2 as i64);
													v293 = sx64(a3);
													v294 = ((-1i64 as i32) as i64);
													v296 = cat_w(add_r(v48, v209), R([vdupq_n_u32(0); 2]));
													id3f5f07e31cdb794(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v232, a1, 2u32, splat64(v291 as u64), splat64(v292 as u64), v293, splat64(v294 as u64), v296, splat64(((v158 as i64)) as u64));
													break 'b32;
												} else {
													break 'b32;
												}
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v219 = bic_r(v165, v145);
								v220 = any(&v219);
								if v220 {
									v301 = v158.wrapping_add(1u32);
									(v157, v158) = (v219, v301);
									continue 'l22;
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
					v161 = bsl_r(v146, splat(4294967295u32 as u32), v144);
					v118 = v161;
					break 'b18;
				}
			} else {
				v118 = v144;
				break 'b18;
			}
		} else {
			v118 = splat(v108 as u32);
			break 'b18;
		}
	}
	return v118;
}

