//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4e9bbcb9decb1f2f(cx: Cx) {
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
	idac0c233f34fcc62(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ea9f200b04bb09c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i6e20e4672312c072(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = ic704d57d1793fb00(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = ice07057a28c3e1de(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = ibcc473374aa3da9b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `ch_pv_waits_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ec08580e55a87d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v34: R<2>;
	let mut v40: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v53: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v79: bool;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v116: u32;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u32;
	'b4: {
		v4 = k;
		v19 = i94be183f87acea95(cx, fp.wrapping_add(12288), v4, a0, a1, a2, a3);
		v20 = i890fc08377bb740b(cx, fp.wrapping_add(12288), v4, a0, a1, a2, v19);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = ied554dd47eef1342(cx, fp.wrapping_add(12288), v24, a0, a1, a2, v19);
			v31 = lda_u32_o(add64(a1, cat_w(add_r(v27, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
			(v36, v37, v38, v39) = (v24, 0u32, v23, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v40 = any(&v36);
					if v40 {
						v48 = clt_r(splat(v37 as u32), v31);
						v49 = and_r(v36, v48);
						v50 = any(&v49);
						if v50 {
							'b13: {
								v53 = add_r(v27, splat(40u32 as u32));
								v58 = lda_u64(add64(a1, cat_w(add_r(v53, splat(8u32.wrapping_mul(v37) as u32)), R([vdupq_n_u32(0); 2]))), v49);
								v59 = ic17a712a4daf8197(cx, fp.wrapping_add(12288), v49, a1, a5, a6, v58);
								v61 = cne_r(v59, splat(4294967295u32 as u32));
								v62 = and_r(v49, v61);
								v63 = bic_r(v49, v62);
								v64 = bic_r(v63, v38);
								v65 = any(&v64);
								if v65 {
									(v75, v76, v77, v78) = (v64, 0u32, v39, v38);
									'l12: loop {
										v79 = any(&v75);
										if v79 {
											v82 = lda_u32(add64(a2, splat64(48u64 as u64)), v75);
											v84 = clt_r(splat(v76 as u32), v82);
											v85 = and_r(v75, v84);
											v86 = any(&v85);
											if v86 {
												'b22: {
													v89 = cne_r(splat(v76 as u32), a3);
													v90 = (v76 as u64);
													v94 = and_r(v89, eq64(and_r(shr64(a4, (v90 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
													v95 = v94;
													v96 = and_r(v85, v95);
													v97 = any(&v96);
													if v97 {
														v100 = i94be183f87acea95(cx, fp.wrapping_add(12288), v96, a0, a1, a2, splat(v76 as u32));
														v101 = idd38722e2dfb310e(cx, fp.wrapping_add(12288), v96, a0, a1, a2, v100, v58);
														v102 = bsl_r(v96, v101, v94);
														v105 = v102;
														break 'b22;
													} else {
														v105 = v94;
														break 'b22;
													}
												}
												v106 = v105;
												v107 = and_r(v85, v106);
												v108 = bsl_r(v107, splat(if true { u32::MAX } else { 0 }), v77);
												v109 = orr_r(v78, v107);
												v110 = bic_r(v85, v109);
												v111 = any(&v110);
												if v111 {
													v113 = v76.wrapping_add(1u32);
													(v75, v76, v77, v78) = (v110, v113, v108, v109);
													continue 'l12;
												} else {
													(v70, v71) = (v109, v108);
													break 'b13;
												}
											} else {
												(v70, v71) = (v78, v77);
												break 'b13;
											}
										} else {
											(v70, v71) = (v78, v77);
											break 'b13;
										}
									}
								} else {
									(v70, v71) = (v38, v39);
									break 'b13;
								}
							}
							v72 = bic_r(v49, v70);
							v73 = any(&v72);
							if v73 {
								v116 = v37.wrapping_add(1u32);
								(v36, v37, v38, v39) = (v72, v116, v70, v71);
								continue 'l3;
							} else {
								(v42, v43) = (v70, v71);
								break 'b9;
							}
						} else {
							(v42, v43) = (v38, v39);
							break 'b9;
						}
					} else {
						(v42, v43) = (v38, v39);
						break 'b9;
					}
				}
				v44 = bic_r(v24, v42);
				v45 = bsl_r(v44, splat(if false { u32::MAX } else { 0 }), v43);
				v34 = v45;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `wv_px_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ec0a0fce2272cf7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(556u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(564u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `k0_is_statement`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4fbcc0dcbaf525ee(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(40u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = i0db0f8ae9b0db77c(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i00d44df1e6600bfc(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `ch_item_reads`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5048947d553de0e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v57: bool;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v114: u32;
	let mut v117: u32;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v21 = 2560u32.wrapping_add(24u32.wrapping_mul(a2));
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (fp as u64).wrapping_add(1792);
		v33 = (((a0.wrapping_add(((v21.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v29 as u64)) as *mut u32).write_unaligned(v33);
		v36 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(((v21.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v42 = v36.wrapping_add(168u32.wrapping_mul(v40));
		v47 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24)) as u64))) as u64)) as *const u32).read_unaligned();
		v48 = ia7a8377a685a5654(cx, fp.wrapping_add(4096), v3, a0, v47, a3);
		if v48 {
			v57 = true;
			break 'b3;
		} else {
			'b7: {
				v51 = (((v29 as u64)) as *const u32).read_unaligned();
				v52 = i92fd62ecaa0fa9b0(cx, fp.wrapping_add(4096), v3, a0, v42, v51);
				v53 = v28.wrapping_sub(v52);
				v54 = (((v29 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v54)) {
					(v59, v60, v61, v62) = (0u32, v53, v11, v19);
					'l6: loop {
						'b13: {
							'b12: {
								v64 = v42.wrapping_add(168u32.wrapping_mul(v59));
								v68 = (((a0.wrapping_add(((v64.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
								v72 = (((a0.wrapping_add(((v64.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v68 > 0u32)) {
									v87 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24.wrapping_add(v60))) as u64))) as u64)) as *const u32).read_unaligned();
									v88 = ia7a8377a685a5654(cx, fp.wrapping_add(4096), v3, a0, v87, a3);
									if v88 {
										v91 = orr_r(v61, v3);
										(v103, v104, v105) = (v91, v60, true);
										break 'b13;
									} else {
										break 'b12;
									}
								} else {
									break 'b12;
								}
							}
							v100 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24.wrapping_add(v60).wrapping_add(v68))) as u64))) as u64)) as *const u32).read_unaligned();
							v101 = ia7a8377a685a5654(cx, fp.wrapping_add(4096), v3, a0, v100, a3);
							if v101 {
								v109 = orr_r(v61, v3);
								(v103, v104, v105) = (v109, v60, true);
								break 'b13;
							} else {
								v112 = v60.wrapping_add(v68.wrapping_add(v72));
								(v103, v104, v105) = (v61, v112, v62);
								break 'b13;
							}
						}
						v106 = bic_r(v3, v103);
						v107 = any(&v106);
						if v107 {
							v114 = v59.wrapping_add(1u32);
							if v107 {
								v117 = (((v29 as u64)) as *const u32).read_unaligned();
								if ((v114 < v117)) {
									(v59, v60, v61, v62) = (v114, v104, v103, v105);
									continue 'l6;
								} else {
									(v75, v76) = (v103, v105);
									break 'b7;
								}
							} else {
								(v75, v76) = (v103, v105);
								break 'b7;
							}
						} else {
							(v75, v76) = (v103, v105);
							break 'b7;
						}
					}
				} else {
					(v75, v76) = (v11, v19);
					break 'b7;
				}
			}
			v77 = bic_r(v3, v75);
			v78 = if any(&v77) { false } else { v76 };
			v57 = v78;
			break 'b3;
		}
	}
	return v57;
}

/// `src_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i505b5b272e61e3dd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19) = (v1, v10, v10);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = clt_r(v18, v15);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v30 = cne_r(v18, a2);
						v31 = v30;
						v32 = and_r(v26, v31);
						v33 = any(&v32);
						if v33 {
							v36 = iba555988538234cf(cx, fp.wrapping_add(17408), v32, a0, v18, a2);
							v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
							v38 = ceq_r(v36, splat((0i64 as i32) as u32));
							v42 = bsl_r(v32, orr_r(v37, and_r(v38, clt_r(v18, a2))), v30);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v30;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = bic_r(v26, v46);
					v50 = bsl_r(v26, add_r(v19, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32))), v19);
					if v27 {
						v52 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19) = (v26, v52, v50);
						continue 'l1;
					} else {
						v22 = v50;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5122acf9e5a56634(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5125f1878ad35adf(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i516815f314dd5666(cx: Cx) {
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
	i0349835861855fe5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `change_rows_change_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i51c717f5cef7c756(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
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
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	id2cda19a67145539(cx, fp.wrapping_add(21504), v7);
	v55 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(21504), v7, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(21504), v7, v58);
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
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v7, v52, v125);
			i0c0f385fee302196(cx, fp.wrapping_add(21504), v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i51fbf856941c5914(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = i0ff6fc9944081103(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = ice07057a28c3e1de(cx, fp.wrapping_add(5632), v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = ice07057a28c3e1de(cx, fp.wrapping_add(5632), v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = i26812921695202d3(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i52170a55a77f4aac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	v1 = k;
	v8 = i0ff6fc9944081103(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = ibfb70a9eb2e3fc1e(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `po_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i52380a22cdc96e87(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: u64;
	let mut v27: R<4>;
	let mut v339: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v333: u64;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v334: u64;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v335: u64;
	let mut v120: R<4>;
	let mut v336: u64;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v337: u64;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v212: R<2>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v343: u64;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v250: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v344: u64;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: R<4>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<4>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	'b3: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u64;
		v27 = fla((fp as u64).wrapping_add(11520), 4);
		v339 = (fp as u64).wrapping_add(11520);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(11776), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v31 = fla((fp as u64).wrapping_add(12032), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v33 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v35 = fla((fp as u64).wrapping_add(12544), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v37 = fla((fp as u64).wrapping_add(12800), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v39 = fla((fp as u64).wrapping_add(12928), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v41 = i0917d11655a0642d(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v42 = fla((fp as u64).wrapping_add(13312), 4);
		v333 = (fp as u64).wrapping_add(13312);
		v43 = i69bcfeae10858601(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v333);
		v44 = fla((fp as u64).wrapping_add(14080), 4);
		v334 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = i3fe96a753451e649(cx, fp.wrapping_add(19456), v4, a0, a1, a2, a3, v334);
		v47 = add64(a1, splat64(16u64 as u64));
		v48 = lda_u64(v47, v4);
		v49 = add64(a1, splat64(56u64 as u64));
		v50 = lda_u32(v49, v4);
		v51 = add_r(v50, splat(1448u32 as u32));
		v52 = mul_r(splat(4u32 as u32), a2);
		v56 = lda_u32_o(add64(v48, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 2]))), v4);
		v57 = ceq_r(v56, v43);
		v58 = lda_u64(v47, v4);
		v59 = lda_u32(v49, v4);
		v64 = lda_u32_o(add64(v58, cat_w(add_r(add_r(v59, splat(1448u32 as u32)), v52), R([vdupq_n_u32(0); 2]))), v4);
		v66 = cne_r(v46, splat(4294967295u32 as u32));
		v67 = bic_r(v4, v66);
		v70 = ceq_r(v64, orr_r(v43, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v71 = lda_u64(v47, v4);
		v72 = lda_u32(v49, v4);
		v73 = add_r(v72, splat(936u32 as u32));
		v78 = lda_u64_o(add64(v71, cat_w(add_r(v73, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v4);
		v79 = i4c93e506f634d5d2(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v80 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
		v81 = v80;
		v82 = and_r(v4, v81);
		v83 = any(&v82);
		if v83 {
			v85 = lda_u64(a1, v82);
			v86 = i5db4b9d2b29e795e(cx, fp.wrapping_add(19456), v82, a0, a1, a2);
			v87 = i62fd701afd87c6c4(cx, fp.wrapping_add(19456), v82, v85, v86);
			v88 = bsl_r(v82, v87, v80);
			v91 = v88;
			break 'b3;
		} else {
			v91 = v80;
			break 'b3;
		}
	}
	'b6: {
		v92 = v91;
		v93 = and_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v97 = v57;
			v98 = and_r(v93, v97);
			v99 = bic_r(v93, v97);
			v101 = lt64(v78, splat64(65536u64 as u64));
			v102 = bic_r(v98, v101);
			{ let v: R<4> = bsl_w(v99, splat64(65536u64 as u64), bsl_w(v102, splat64(65536u64 as u64), v78)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v99, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v109 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			{ let v: R<4> = v109; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v111 = fla((fp as u64).wrapping_add(17920), 4);
			cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v93, 48);
			v115 = v93;
			break 'b6;
		} else {
			v115 = v15;
			break 'b6;
		}
	}
	v116 = bic_r(v4, v115);
	v117 = any(&v116);
	if v117 {
		'b11: {
			v119 = fla((fp as u64).wrapping_add(15360), 4);
			v335 = (fp as u64).wrapping_add(15360);
			v120 = fla((fp as u64).wrapping_add(15616), 4);
			v336 = (fp as u64).wrapping_add(15616);
			v121 = iec36d47833934e2d(cx, fp.wrapping_add(19456), v116, a0, a1, a2, v335, v336);
			v122 = ceq_r(v121, splat(4294967295u32 as u32));
			v123 = v122;
			v124 = and_r(v116, v123);
			v125 = any(&v124);
			if v125 {
				v128 = lda_u64(a1, v124);
				v129 = ibcee516461831e3e(cx, fp.wrapping_add(19456), v124, a0, a1, a2);
				v130 = i0917d11655a0642d(cx, fp.wrapping_add(19456), v124, a0, a1, a2);
				v131 = i667364f0b6790664(cx, fp.wrapping_add(19456), v124, v128, v129, v130);
				v133 = bsl_r(v124, cne_r(v131, splat(4294967295u32 as u32)), v122);
				v136 = v133;
				break 'b11;
			} else {
				v136 = v122;
				break 'b11;
			}
		}
		v137 = v136;
		v138 = and_r(v116, v137);
		v139 = fla((fp as u64).wrapping_add(17920), 4);
		cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v138, 48);
		v141 = orr_r(v115, v138);
		v142 = bic_r(v116, v141);
		v143 = any(&v142);
		if v143 {
			'b16: {
				v145 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v147 = cne_r(v145, splat(4294967295u32 as u32));
				v148 = and_r(v142, v147);
				v149 = bic_r(v142, v147);
				v150 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v151 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v152 = bsl_r(v149, v151, v150);
				v153 = fla((fp as u64).wrapping_add(13568), 4);
				v337 = (fp as u64).wrapping_add(13568);
				v154 = i7f3aca8f0fb668fd(cx, fp.wrapping_add(19456), v142, v41, v43, v337);
				{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v142, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v156 = i9b00bd6dc03c5c71(cx, fp.wrapping_add(19456), v142, a0, v152, splat64(0u64 as u64), splat(0u32 as u32));
				{ let v: R<4> = v156; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v142, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v142, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v158 = and_r(v142, v66);
				v159 = bic_r(v142, v66);
				v160 = any(&v158);
				if v160 {
					v163 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v164 = cat_w(v163, R([vdupq_n_u32(0); 2]));
					v165 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v169 = orr_r(v154, shlv64(v164, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v165), R([vdupq_n_u32(0); 2]))), splat(63))));
					v170 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v171 = add_r(v170, splat(1u32 as u32));
					v172 = add64(v27, splat64(1024u64 as u64));
					v173 = i2a7d3798f0ccd2a6(cx, fp.wrapping_add(19456), v158, a0, v152, v169, v171, v339.wrapping_add(1024u64));
					v176 = v173;
					break 'b16;
				} else {
					v176 = splat64(v20 as u64);
					break 'b16;
				}
			}
			'b19: {
				v177 = any(&v159);
				if v177 {
					v179 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v180 = add64(v27, splat64(1024u64 as u64));
					v181 = i2a7d3798f0ccd2a6(cx, fp.wrapping_add(19456), v159, a0, v152, v154, v179, v339.wrapping_add(1024u64));
					v182 = bsl_w(v159, v181, v176);
					v185 = v182;
					break 'b19;
				} else {
					v185 = v176;
					break 'b19;
				}
			}
			'b24: {
				{ let v: R<4> = v185; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v142, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v142, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v187 = i4c93e506f634d5d2(cx, fp.wrapping_add(19456), v142, a0, a1, a2);
				v189 = ceq_r(v187, R([vdupq_n_u32(0); 2]));
				v190 = and_r(v142, v189);
				v191 = any(&v190);
				if v191 {
					'b25: {
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v195 = v57;
						v196 = and_r(v190, v195);
						v197 = any(&v196);
						if v197 {
							v205 = lt64(v78, splat64(65536u64 as u64));
							v206 = bic_r(v196, v205);
							{ let v: R<4> = bsl_w(v206, splat64(65536u64 as u64), v78); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v196, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v196, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v196, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v212 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = orr_r(v212, splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v215 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					{ let v: R<4> = v215; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v190, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v190, 48);
					v218 = orr_r(v141, v190);
					v200 = v218;
					break 'b24;
				} else {
					v200 = v141;
					break 'b24;
				}
			}
			v201 = bic_r(v142, v200);
			v202 = any(&v201);
			if v202 {
				'b32: {
					v220 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v221 = fla((fp as u64).wrapping_add(16384), 4);
					v343 = (fp as u64).wrapping_add(16384);
					v222 = icea554186feb9441(cx, fp.wrapping_add(19456), v201, a0, a1, a2, v152, v43, v220, v343);
					v223 = v70;
					v224 = bic_r(v201, v223);
					{ let v: R<4> = bsl_w(v224, v222, v78); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v201, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v201, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v227 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = bsl_r(v224, v227, splat(7u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v201, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v230 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v232 = cne_r(v230, splat(0u32 as u32));
					v233 = and_r(v201, v232);
					v234 = any(&v233);
					if v234 {
						'b33: {
							v237 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v239 = lt64(splat64(65536u64 as u64), v237);
							v240 = and_r(v233, v239);
							v241 = any(&v240);
							if v241 {
								{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v240, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v240, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v250 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = orr_r(v250, splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v233, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v244 = and_r(v201, v66);
					v245 = any(&v244);
					if v245 {
						v256 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
						v257 = fla((fp as u64).wrapping_add(17152), 4);
						v344 = (fp as u64).wrapping_add(17152);
						v258 = i69bcfeae10858601(cx, fp.wrapping_add(19456), v244, a0, a1, v46, v256, v344);
						v259 = lda_u64(v47, v244);
						v260 = lda_u32(v49, v244);
						v261 = add_r(v260, splat(1448u32 as u32));
						v266 = lda_u32_o(add64(v259, cat_w(add_r(v261, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v244);
						v268 = ceq_r(v266, v258);
						v269 = and_r(v244, v268);
						v270 = any(&v269);
						if v270 {
							v285 = lda_u64(v47, v269);
							v286 = lda_u32(v49, v269);
							v287 = add_r(v286, splat(936u32 as u32));
							v292 = lda_u64_o(add64(v285, cat_w(add_r(v287, mul_r(splat(8u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v269);
							v294 = lt64(v292, splat64(65536u64 as u64));
							v295 = bic_r(v269, v294);
							v297 = bsl_w(v269, bsl_w(v295, splat64(65536u64 as u64), v292), splat64(65536u64 as u64));
							v273 = v297;
							break 'b38;
						} else {
							v273 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v273 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v274 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v275 = ge64(splat64(4294967295u64 as u64), v274);
					v278 = and_r(v275, ge64(splat64(4294967295u64 as u64), v273));
					v279 = and_r(v201, v278);
					v281 = shr64(mul64(v274, v273), (16u64 as u32) % 64);
					v282 = bic_r(v201, v279);
					v283 = any(&v282);
					if v283 {
						v301 = ge64(v274, v273);
						v302 = bic_r(v282, v301);
						v303 = bsl_w(v302, v273, v274);
						v304 = bsl_w(v302, v274, v273);
						v306 = ia535c5f3056ad31d(cx, fp.wrapping_add(20992), v282, shr64(v303, (16u64 as u32) % 64), v304);
						v307 = bsl_w(v282, v306, v281);
						v310 = v307;
						break 'b41;
					} else {
						v310 = v281;
						break 'b41;
					}
				}
				'b44: {
					{ let v: R<4> = v310; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v201, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v201, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v312 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v314 = cne_r(v312, splat(0u32 as u32));
					v315 = bic_r(v201, v314);
					v316 = any(&v315);
					if v316 {
						v318 = i6582d1c739864192(cx, fp.wrapping_add(19456), v315, a0, a1, a2, a3, v222);
						v319 = bsl_w(v315, v318, splat64(18446744073709551615u64 as u64));
						v322 = v319;
						break 'b44;
					} else {
						v322 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v324 = ne64(v322, splat64(18446744073709551615u64 as u64));
					v325 = and_r(v201, v324);
					v326 = any(&v325);
					if v326 {
						{ let v: R<4> = v322; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v325, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v325, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v201, 48);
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

/// `phase_ixplace`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i524a7781e30ab089(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v7: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v138: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v162: R<2>;
	v7 = k;
	v28 = fla((fp as u64).wrapping_add(3584), 480);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v7, 480);
	v30 = fla((fp as u64).wrapping_add(3804), 480);
	v31 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v32 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v31); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v33 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v34 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v33); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v35 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = i8997ee3a373c8240(cx, fp.wrapping_add(21504), v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32_o(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v39);
			v49 = fla((fp as u64).wrapping_add(3588), 480);
			v50 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 480);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
					v58 = bsl_r(v53, { let w0 = words2(v48); let w1 = words2(v57); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32_o(add64(a0, cat_w(v59, R([vdupq_n_u32(0); 2]))), v53);
					v69 = lo::<2, 4>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v73 = add64(a0, cat_w(add_r(v69, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 2])));
					v74 = fla((fp as u64).wrapping_add(3808), 480);
					v75 = ld_u32(((fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
					sta_u32_o(v73, v53, add_r(v75, v58));
					v78 = add_r(v42, splat(72u32 as u32));
					v82 = lda_u32_o(add64(a0, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v98 = lda_u32_o(add64(a0, cat_w(v78, R([vdupq_n_u32(0); 2]))), v85);
						v104 = add64(a0, cat_w((lo::<2, 4>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 2])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 2]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32_o(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = i9088c05b95f7e1e6(cx, fp.wrapping_add(21504), v85, v107, v58, v111, v115);
						sta_u8_o(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v125 = lda_u32_o(add64(a0, cat_w(add_r(v121, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v141 = lda_u32_o(add64(a0, cat_w(v121, R([vdupq_n_u32(0); 2]))), v133);
						v145 = lo::<2, 4>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v150 = add64(a0, cat_w(add_r(v145, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v34.0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32_o(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = ic2fd1fb6d8915521(cx, fp.wrapping_add(21504), v133, v151, v58, v157);
						sta_u64_o(v150, v133, v158);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((fp as u64).wrapping_add(21760), 480);
			cpyb((fp as u64).wrapping_add(21760), (fp as u64).wrapping_add(3584), &v90, 480);
			v166 = i8997ee3a373c8240(cx, fp.wrapping_add(37888), v90, a0, v164, v32);
			v170 = lda_u32_o(add64(a0, cat_w(add_r(v166, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v90);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v185 = lda_u32_o(add64(a0, cat_w(v179, R([vdupq_n_u32(0); 2]))), v175);
				v189 = lo::<2, 4>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v193 = add64(a0, cat_w(add_r(v189, v190), R([vdupq_n_u32(0); 2])));
				v194 = fla((fp as u64).wrapping_add(3808), 480);
				v195 = ld_u32(((fp as u64).wrapping_add(3808)) as *const u8, iota(0), 480);
				v196 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
				sta_u32_o(v193, v175, add_r(v195, bsl_r(v175, { let w0 = words2(v48); let w1 = words2(v196); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]))));
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v205 = lda_u32_o(add64(a0, cat_w(v200, R([vdupq_n_u32(0); 2]))), v175);
				v212 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190), R([vdupq_n_u32(0); 2])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64_o(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 2]))), v175);
				v222 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
				sta_u32_o(v212, v175, and_r(v222, splat(((!1u32)) as u32)));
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

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i52dc4eb19146607a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<2>;
	let mut v132: R<4>;
	let mut v205: u64;
	let mut v134: u64;
	let mut v204: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<2>;
	let mut v179: u64;
	let mut v207: u64;
	let mut v181: R<2>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	id2cda19a67145539(cx, fp.wrapping_add(25088), v8);
	v55 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25088), v8, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25088), v8, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words2(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((fp as u64).wrapping_add(22016), 4);
					v205 = (fp as u64).wrapping_add(22016);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					v204 = v134.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v204 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v204 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								i390fdba77791c2cc(cx, fp.wrapping_add(25088), v161, v120, (lo::<2, 4>(v169)), v205);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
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
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v207 = v179.wrapping_shl(5u64 as u32);
							v181 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v182 = i61bcfa55701745d2(cx, fp.wrapping_add(25088), v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
									continue 'l30;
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
			}
		}
	}
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i52f82c5914db2488(cx: Cx) {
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
	iae2804387dc362e9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5307d571fcab2a00(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i31434b7f8e92c9fb(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = ib2db6f2c241a9775(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = iee6a88f93748ac73(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53a6b41b967d4e9d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	v1 = k;
	v11 = iba7141f2ec081c6a(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
	v15 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
	v16 = lda_u32(v15, v1);
	v18 = clt_r(v11, v16);
	v19 = bic_r(v1, v18);
	v20 = bsl_r(v19, v16, v11);
	v21 = iba7141f2ec081c6a(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
	v22 = i20b59d901d3af00d(cx, fp.wrapping_add(5632), v1, a0, a1, a2, a3);
	v24 = lo::<2, 4>(shr64(v22, (32u64 as u32) % 64));
	v26 = ib06379f3ebe98f8d(cx, fp.wrapping_add(5632), v1, a0, a1, a2, v24, (lo::<2, 4>(v22)), 2u32, 3u32, a3);
	v27 = add_r(v21, v26);
	v29 = clt_r(v27, v20);
	v30 = bic_r(v1, v29);
	v31 = bsl_r(v30, v27, v20);
	v32 = lda_u32(v15, v1);
	v34 = clt_r(v31, v32);
	v35 = bic_r(v1, v34);
	return bsl_r(v35, v32, v31);
}

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53a962e1a78cae1a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53b8025cec7aafe9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: u64;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i4bf8919d35c2485d(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i4bf8919d35c2485d(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53d29fadf9a37259(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v34: u64;
	let mut v40: R<4>;
	let mut v41: i64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v24: R<2>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = i97c2483ec8ffd8d3(cx, fp.wrapping_add(4608), v29, a1, a2, ((((v34.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v41 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v29, a0, v17);
					v43 = ne64(v40, splat64(v41 as u64));
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, splat64(v41 as u64));
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `st_grouped`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i53d3b5b9bbe6d04e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v26: bool;
	'b5: {
		v0 = k;
		v12 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v14 = ((v12 & 234881024u32)).wrapping_shr(25u32 as u32);
		v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 == 6u32);
		if v18 {
			v20 = (v14 == 1u32);
			if v20 {
				v23 = v20;
				break 'b5;
			} else {
				v26 = (v14 == 2u32);
				v23 = v26;
				break 'b5;
			}
		} else {
			v23 = v18;
			break 'b5;
		}
	}
	return v23;
}

/// `sk_register`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i542e9ec2627063fc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = ld_u32(base_on(&v12, 0u64.wrapping_add((v16 as u64))), ix_on(v12, v19), 4);
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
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
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5434e61b0f1745d0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	'b5: {
		v1 = k;
		v14 = a2.wrapping_add(324u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v19 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v15 as u32), a3), splat(0u32 as u32))));
		v22 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v19), 1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v1, v24);
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = (((v14 as u64)) as *const u32).read_unaligned();
				v33 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v29 as u32), a3), splat(0u32 as u32))));
				v36 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v26, v33), 1);
				v37 = i7ee742356a8b8fcc(cx, fp.wrapping_add(2560), v26, a0, v36, a4);
				v38 = (a5 == 6u32);
				if v38 {
					v47 = splat(if v38 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v44 = i2fdc3cf64cd83d98(cx, fp.wrapping_add(2560), v26, a0, v37);
					v45 = cne_r(v44, splat(a5 as u32));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v26, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v14 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = i0f8bc89184010876(cx, fp.wrapping_add(2560), v49, splat64(a0 as u64), a1, v59, a6);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 2])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v26, v66);
			v68 = orr_r(v25, v67);
			v69 = bic_r(v26, v68);
			v70 = bsl_r(v69, v37, splat(4294967295u32 as u32));
			v41 = v70;
			break 'b5;
		} else {
			v41 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v41;
}

