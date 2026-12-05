//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1208d11b914d03c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u64;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v98, v76, 11u32, cat_w(add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 1]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (cx.fp as u64).wrapping_add(19968);
				iaed23c6a15af1a49(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v51, v68);
				v125 = (cx.fp as u64).wrapping_add(42496);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 216);
				v128 = (((v65.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v51, v128);
				ib3e936bae3dd0f85(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v119, v123, v129, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i127468faaef06a55(cx: Cx) {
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
	i0c7288a2cab296a8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i128938a8fa3d3e2d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v42: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	'b4: {
		v1 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v19 = i8bf9c355de881c98(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
		(((a3 as u64)) as *mut u32).write_unaligned(4294967295u32);
		(((a4 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v22 = i1fb9c5a2a91658b1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
		v23 = idd26548d97743222(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v16, v19, v22);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lo::<1, 2>(v19);
			v32 = (((v18.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			(v37, v38, v39) = (v27, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v40 = any(&v37);
					if v40 {
						v50 = clt_r(v38, splat(v32 as u32));
						v53 = and_r(v50, ceq_r(v39, splat(4294967295u32 as u32)));
						v54 = and_r(v37, v53);
						v55 = any(&v54);
						if v55 {
							v58 = cne_r(v30, splat(0u32 as u32));
							v59 = v58;
							v60 = and_r(v54, v59);
							v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(0u32 as u32))));
							v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((v18 as u64))), ix_on(v60, v64), 1);
							v70 = and_r(v58, ceq_r(v67, v30));
							v71 = and_r(v54, v70);
							v72 = bsl_r(v71, v38, v39);
							v73 = bic_r(v54, v26);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v38, splat(1u32 as u32)), v38);
								(v37, v38, v39) = (v73, v78, v72);
								continue 'l3;
							} else {
								v42 = v72;
								break 'b9;
							}
						} else {
							v42 = v39;
							break 'b9;
						}
					} else {
						v42 = v39;
						break 'b9;
					}
				}
				v44 = ceq_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v27, v44);
				v46 = orr_r(v26, v45);
				v47 = bic_r(v27, v46);
				v48 = any(&v47);
				if v48 {
					v81 = mul_r(splat(8u32 as u32), v42);
					v84 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v81, splat(3u32 as u32))));
					v87 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v47, v84), 1);
					(((a4 as u64)) as *mut u32).write_unaligned((words1(v87)[last(&v47)] as u32));
					v91 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v81, splat(2u32 as u32))));
					v94 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v47, v91), 1);
					(((a3 as u64)) as *mut u32).write_unaligned((words1(v94)[last(&v47)] as u32));
					v96 = bsl_r(v47, v42, splat(4294967295u32 as u32));
					v35 = v96;
					break 'b4;
				} else {
					v35 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12db7c124e0f3a5f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v64: R<1>;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, splat(0u32 as u32), splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(v29, v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v29), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, v29, v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v64 = bsl_r(v59, add_r(v29, splat(1u32 as u32)), v29);
									(v28, v29, v30, v31) = (v59, v64, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12e58b92cbb60437(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = ie02b4facf359568c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i2c06d05e04b1ae25(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ic580ee1b7e723162(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12eebd1f670b9aec(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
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

/// `po_estimate`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1314ee3e8909c00c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v182: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v173: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v184: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v185: R<2>;
	let mut v133: bool;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v225: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	'b5: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = (l64(a0)[first(&v3) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3) & 7] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a6)[first(&v3) & 7] as u64);
		v33 = eq64(a6, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = i25053082972f322e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
				sta_u32(a6, v3, splat(3u32 as u32));
				v41 = ceq_r(a4, splat(0u32 as u32));
				v42 = and_r(v3, v41);
				v43 = any(&v42);
				if v43 {
					v49 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v42, a5, 65536u64);
					(v52, v53) = (v42, v49);
					break 'b6;
				} else {
					(v52, v53) = (v11, splat64(v14 as u64));
					break 'b6;
				}
			}
			v54 = bic_r(v3, v52);
			v55 = any(&v54);
			if v55 {
				(v59, v60, v61, v62, v63, v64, v65) = (v54, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v59);
						if v66 {
							v72 = clt_r(v60, v38);
							v75 = and_r(v72, clt_r(v60, splat(16u32 as u32)));
							v76 = and_r(v59, v75);
							v77 = any(&v76);
							if v77 {
								'b21: {
									v83 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v60.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v84 = and_r(v76, v83);
									v85 = bic_r(v76, v84);
									v86 = bic_r(v85, v52);
									v87 = any(&v86);
									if v87 {
										'b23: {
											v90 = fla((cx.fp as u64).wrapping_add(11776), 8);
											v91 = (words1(v60)[first(&v86) & 7] as u32);
											v92 = i32a4f5c809e6dc9d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a1, a2, v91, v90);
											v93 = fla((cx.fp as u64).wrapping_add(13056), 24);
											i77b32e5966cad65d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a3, v91, v93);
											v95 = ceq_r(v92, splat(4u32 as u32));
											v97 = orr_r(v95, ceq_r(v92, splat(5u32 as u32)));
											v98 = v97;
											v99 = and_r(v86, v98);
											v100 = any(&v99);
											if v100 {
												v111 = ld64n((cx.fp as u64).wrapping_add(11776) as u64);
												v112 = fla((cx.fp as u64).wrapping_add(12288), 8);
												v113 = (words1(v60)[first(&v99) & 7] as u32);
												v114 = i458d0f7a9fef511e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v99, a0, a3, v113, v111, v112);
												v115 = bsl_r(v99, v114, v97);
												v118 = v115;
												break 'b23;
											} else {
												v118 = v97;
												break 'b23;
											}
										}
										'b33: {
											v119 = v118;
											v120 = and_r(v86, v119);
											v121 = bic_r(v86, v119);
											v122 = any(&v120);
											if v122 {
												v124 = fla((cx.fp as u64).wrapping_add(12288), 8);
												v125 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
												v126 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, v125, 65536u64);
												v127 = bsl_w(v120, v126, v61);
												v128 = bsl_r(v120, splat(1u32 as u32), v62);
												(v131, v132) = (v127, v128);
												break 'b33;
											} else {
												(v131, v132) = (v61, v62);
												break 'b33;
											}
										}
										'b41: {
											v133 = any(&v121);
											if v133 {
												'b44: {
													v135 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
													v137 = eq64(v135, splat64(0u64 as u64));
													v138 = and_r(v121, v137);
													v139 = bic_r(v121, v137);
													v140 = any(&v138);
													if v140 {
														v154 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v138, a5, 65536u64);
														v155 = bsl_w(v138, v154, v131);
														v156 = bsl_r(v138, splat(4u32 as u32), v132);
														(v159, v160) = (v155, v156);
														break 'b44;
													} else {
														(v159, v160) = (v131, v132);
														break 'b44;
													}
												}
												v161 = any(&v139);
												if v161 {
													v163 = fla((cx.fp as u64).wrapping_add(13072), 24);
													v164 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
													v165 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v139, v164, 65536u64);
													v166 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
													v168 = bsl_w(v139, bsl_w(v139, { let w0 = l64(v165); let w1 = l64(v166); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v159);
													v169 = bsl_r(v139, splat(2u32 as u32), v160);
													(v143, v144) = (v168, v169);
													break 'b41;
												} else {
													(v143, v144) = (v159, v160);
													break 'b41;
												}
											} else {
												(v143, v144) = (v131, v132);
												break 'b41;
											}
										}
										v145 = ceq_r(v63, splat(4294967295u32 as u32));
										v148 = orr_r(v145, lt64(v143, v64));
										v149 = and_r(v86, v148);
										v150 = bsl_w(v149, v143, v64);
										v151 = bsl_r(v149, v144, v65);
										v152 = bsl_r(v149, v60, v63);
										(v103, v104, v105, v106, v107) = (v143, v144, v152, v150, v151);
										break 'b21;
									} else {
										(v103, v104, v105, v106, v107) = (v61, v62, v63, v64, v65);
										break 'b21;
									}
								}
								v108 = bic_r(v76, v52);
								v109 = any(&v108);
								if v109 {
									v173 = bsl_r(v108, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62, v63, v64, v65) = (v108, v173, v103, v104, v105, v106, v107);
									continue 'l9;
								} else {
									(v68, v69, v70) = (v106, v107, v105);
									break 'b14;
								}
							} else {
								(v68, v69, v70) = (v64, v65, v63);
								break 'b14;
							}
						} else {
							(v68, v69, v70) = (v64, v65, v63);
							break 'b14;
						}
					}
					if v55 {
						sta_u32(a6, v54, v69);
						(v179, v180, v181) = (v54, splat(0u32 as u32), v68);
						'l22: loop {
							'b32: {
								v182 = any(&v179);
								if v182 {
									v187 = clt_r(v180, v38);
									v190 = and_r(v187, clt_r(v180, splat(16u32 as u32)));
									v191 = and_r(v179, v190);
									v192 = any(&v191);
									if v192 {
										'b38: {
											v197 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v200 = orr_r(v197, ceq_r(v180, v70));
											v201 = and_r(v191, v200);
											v202 = bic_r(v191, v201);
											v203 = bic_r(v202, v52);
											v204 = any(&v203);
											if v204 {
												v207 = fla((cx.fp as u64).wrapping_add(11776), 24);
												v208 = (words1(v180)[first(&v203) & 7] as u32);
												i77b32e5966cad65d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v203, a0, a3, v208, v207);
												v210 = fla((cx.fp as u64).wrapping_add(11784), 24);
												v211 = ld_u64(((cx.fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
												v213 = lt64(splat64(1u64 as u64), v211);
												v214 = bic_r(v203, v213);
												v215 = bsl_w(v214, splat64(1u64 as u64), v211);
												v217 = bsl_w(v203, bsl_w(v203, { let w0 = l64(v181); let w1 = l64(v215); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v181);
												v220 = v217;
												break 'b38;
											} else {
												v220 = v181;
												break 'b38;
											}
										}
										v221 = bic_r(v191, v52);
										v222 = any(&v221);
										if v222 {
											v225 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
											(v179, v180, v181) = (v221, v225, v220);
											continue 'l22;
										} else {
											v184 = v220;
											break 'b32;
										}
									} else {
										v184 = v181;
										break 'b32;
									}
								} else {
									v184 = v181;
									break 'b32;
								}
							}
							v185 = bsl_w(v54, v184, v53);
							v47 = v185;
							break 'b5;
						}
					} else {
						v47 = v53;
						break 'b5;
					}
				}
			} else {
				v47 = v53;
				break 'b5;
			}
		} else {
			v45 = i314048b0adeb1530(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, a2, a3, a4, a5, v31);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13bc4e318879a52e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v58: u32;
	let mut v65: u64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v234: u64;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v142: R<1>;
	let mut v243: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v655: u64;
	let mut v656: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v339: R<1>;
	let mut v356: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v426: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v392: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v464: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v495: bool;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v486: u32;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v497: R<1>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v498: u64;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v523: u64;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v565: bool;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v620: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v573: u64;
	let mut v575: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v586: R<1>;
	v14 = k;
	v58 = 0u32;
	v65 = 0u64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v14, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v145 = fla((cx.fp as u64).wrapping_add(20992), 176);
			v146 = fla((cx.fp as u64).wrapping_add(26624), 176);
			ida194bdcd038da8e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v90, v93);
			v148 = fla((cx.fp as u64).wrapping_add(59392), 176);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(59392), &v14, 176);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26624), &v14, 176);
			v151 = (cx.fp as u64).wrapping_add(32256);
			v153 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v154 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v153);
			v155 = (cx.fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v155 as u64) as *mut u8, 0, 16);
			(((v155 as u64)) as *mut u64).write_unaligned(v154);
			v158 = (cx.fp as u64).wrapping_add(46856);
			v160 = (((v154.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v158 as u64)) as *mut u32).write_unaligned(v160);
			v162 = (cx.fp as u64).wrapping_add(47616);
			core::ptr::copy((v155 as u64) as *const u8, (v162 as u64) as *mut u8, 16);
			v164 = (cx.fp as u64).wrapping_add(32768);
			core::ptr::copy((v162 as u64) as *const u8, (v164 as u64) as *mut u8, 16);
			core::ptr::copy((v164 as u64) as *const u8, (v151 as u64) as *mut u8, 16);
			v168 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v168);
			v171 = (((v90.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v171);
			v173 = fla((cx.fp as u64).wrapping_add(21016), 176);
			v174 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v176 = lda_u32(add64(v174, splat64(332u64 as u64)), v14);
			v179 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v180 = fla((cx.fp as u64).wrapping_add(34304), 24);
			v181 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = sub_r(v176, splat(1u32 as u32));
			v183 = fla((cx.fp as u64).wrapping_add(35072), 24);
			v184 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 176)) as *const u64).read_unaligned();
			ib1fcfb6f1104df15(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v184, v182);
			v186 = fla((cx.fp as u64).wrapping_add(49152), 24);
			cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(49152), &v14, 24);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35072), &v14, 24);
			v189 = i33b5501eb23574e4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v180);
			v190 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, splat64(v151 as u64), v180, v189);
			v192 = ceq_r(v190, splat(4294967295u32 as u32));
			v193 = bic_r(v14, v192);
			v194 = bsl_r(v193, splat(0u32 as u32), v176);
			v195 = add_r(v194, splat(2u32 as u32));
			v197 = add_r(v195, mul_r(splat(2u32 as u32), v179));
			v198 = fla((cx.fp as u64).wrapping_add(46592), 16);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v200 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v201 = fla((cx.fp as u64).wrapping_add(46600), 16);
			v202 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v206 = lda_u32(add64(v200, cat_w(add_r(v202, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v208 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v213 = lda_u32(add64(v208, cat_w(add_r(v209, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v215 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v216 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v220 = lda_u32(add64(v215, cat_w(add_r(v216, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v222 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v223 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v227 = lda_u32(add64(v222, cat_w(add_r(v223, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			v230 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v227, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v234 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v238 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v240, v241, v242) = (v14, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v243 = any(&v240);
					if v243 {
						v247 = clt_r(v241, v197);
						v248 = and_r(v240, v247);
						v249 = any(&v248);
						if v249 {
							'b24: {
								v252 = (words1(v241)[first(&v248) & 7] as u32);
								v253 = i4c28b93c904a2a8c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v145, v169, v194, v197, v252, v238, a30, a31, a27);
								v256 = bsl_r(v248, splat(((v253.wrapping_shr(32u64 as u32) as u32)) as u32), v241);
								v259 = clt_r(a30, splat(((v253 as u32)) as u32));
								v260 = and_r(v248, v259);
								v261 = bic_r(v248, v259);
								v263 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v265 = ld_u32(base_on(&v260, 0u64.wrapping_add((v238 as u64))), ix_on(v260, a30), 4);
								v266 = bsl_r(v261, splat(4294967295u32 as u32), v265);
								v267 = fla((cx.fp as u64).wrapping_add(38680), 32);
								{ let i = words1(iota(0)); stj_u8(v248, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38680)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v269 = fla((cx.fp as u64).wrapping_add(38681), 32);
								{ let i = words1(iota(0)); stj_u8(v248, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38681)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v271 = fla((cx.fp as u64).wrapping_add(38684), 32);
								{ let i = words1(iota(0)); stj_u32(v248, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38684)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v274 = cne_r(v266, splat(4294967295u32 as u32));
								v275 = and_r(v248, v274);
								v276 = any(&v275);
								if v276 {
									v279 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v280 = fla((cx.fp as u64).wrapping_add(39680), 32);
									i717fb85e7d73948c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v275, v145, v169, v172, v194, v266);
									v282 = fla((cx.fp as u64).wrapping_add(54272), 32);
									cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(54272), &v275, 32);
									cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(39680), &v275, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v287 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v288 = v287;
								v289 = and_r(v248, v288);
								v290 = bic_r(v248, v288);
								v291 = any(&v289);
								if v291 {
									v293 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v294 = i33b5501eb23574e4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v289, v293);
									v297 = v294;
									break 'b27;
								} else {
									v297 = splat64(v65 as u64);
									break 'b27;
								}
							}
							'b30: {
								v298 = bsl_w(v290, splat64(0u64 as u64), v297);
								v299 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v300 = v299;
								v301 = and_r(v248, v300);
								v302 = bic_r(v248, v300);
								v303 = any(&v301);
								if v303 {
									v305 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v306 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v301, splat64(v151 as u64), v305, v298);
									v309 = v306;
									break 'b30;
								} else {
									v309 = splat(v58 as u32);
									break 'b30;
								}
							}
							v310 = bsl_r(v302, splat(4294967295u32 as u32), v309);
							v311 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v312 = v311;
							v313 = and_r(v248, v312);
							v314 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38681)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v315 = and_r(v311, v314);
							v316 = ceq_r(v310, splat(4294967295u32 as u32));
							v317 = and_r(v315, v316);
							v318 = mul_r(splat(2u32 as u32), a30);
							v321 = add64(splat64(a28 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v322 = v317;
							v323 = bic_r(v248, v322);
							{ let i = words1(v318); stj_u32(v248, bsl_r(v323, splat(4294967295u32 as u32), v266), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v326 = add_r(v318, splat(1u32 as u32));
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v330 = lo::<1, 2>(v298);
							{ let i = words1(v326); stj_u32(v248, v330, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v334, v335, v336) = (v248, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v337 = any(&v334);
									if v337 {
										v348 = and_r(v317, clt_r(v335, a30));
										v351 = and_r(v348, ceq_r(v336, splat(4294967295u32 as u32)));
										v352 = and_r(v334, v351);
										v353 = any(&v352);
										if v353 {
											'b41: {
												v356 = mul_r(splat(2u32 as u32), v335);
												v359 = add64(splat64(a28 as u64), mul64(cat_w(v356, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v360 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v352, v356), 4);
												v361 = cne_r(v360, splat(4294967295u32 as u32));
												v362 = v361;
												v363 = and_r(v352, v362);
												v364 = add_r(v356, splat(1u32 as u32));
												v368 = ld_u32(base_on(&v363, 0u64.wrapping_add((a28 as u64))), ix_on(v363, v364), 4);
												v370 = and_r(v361, ceq_r(v368, v330));
												v371 = v370;
												v372 = and_r(v352, v371);
												v373 = any(&v372);
												if v373 {
													v376 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v372, v356), 4);
													v377 = fla((cx.fp as u64).wrapping_add(41984), 32);
													i717fb85e7d73948c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v372, v145, v169, v172, v194, v376);
													v379 = fla((cx.fp as u64).wrapping_add(54272), 32);
													cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(54272), &v372, 32);
													v381 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v382 = i39c1502bc3240676(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v372, v377, v381);
													v383 = bsl_r(v372, v382, v370);
													v386 = v383;
													break 'b41;
												} else {
													v386 = v370;
													break 'b41;
												}
											}
											v387 = v386;
											v388 = and_r(v352, v387);
											v389 = bsl_r(v388, v335, v336);
											if v353 {
												v392 = bsl_r(v352, add_r(v335, splat(1u32 as u32)), v335);
												(v334, v335, v336) = (v352, v392, v389);
												continue 'l31;
											} else {
												v339 = v389;
												break 'b36;
											}
										} else {
											v339 = v336;
											break 'b36;
										}
									} else {
										v339 = v336;
										break 'b36;
									}
								}
								'b42: {
									v341 = and_r(v317, ceq_r(v339, splat(4294967295u32 as u32)));
									v342 = v341;
									v343 = and_r(v248, v342);
									v344 = bic_r(v248, v342);
									v345 = any(&v343);
									if v345 {
										v395 = fla((cx.fp as u64).wrapping_add(38656), 32);
										v396 = ib5150624f1f389cc(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v343, v395);
										v399 = v396;
										break 'b42;
									} else {
										v399 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b48: {
									v400 = bsl_r(v344, splat(0u32 as u32), v399);
									v401 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v402 = bsl_r(v344, splat(0u32 as u32), splat(1u32 as u32));
									v403 = fla((cx.fp as u64).wrapping_add(42496), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v402, a30, a31, a27);
									v405 = fla((cx.fp as u64).wrapping_add(49664), 8);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49664), &v248, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v248, 8);
									v408 = fla((cx.fp as u64).wrapping_add(42752), 8);
									v409 = fla((cx.fp as u64).wrapping_add(43008), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v400, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(43008), (cx.fp as u64).wrapping_add(49664), &v248, 8);
									cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(43008), &v248, 8);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v248, 16);
									v414 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v415 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v419 = lda_u32(add64(v414, cat_w(add_r(v415, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v248, 16);
									v421 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v422 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v426 = lda_u32(add64(v421, cat_w(add_r(v422, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v248, 16);
									v428 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v429 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v433 = lda_u32(add64(v428, cat_w(add_r(v429, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									v434 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v437 = and_r(v341, clt_r(add_r(v419, v434), v213));
									v438 = v437;
									v439 = and_r(v248, v438);
									v440 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v444 = and_r(v437, cle_r(add_r(add_r(v426, v440), v400), v220));
									v445 = v444;
									v446 = and_r(v248, v445);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v451 = and_r(v444, clt_r(add_r(v433, v447), v230));
									v452 = and_r(v248, v451);
									v453 = any(&v452);
									if v453 {
										cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v452, 16);
										v456 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
										v457 = add_r(v456, splat(88u32 as u32));
										v460 = and_r(v457, splat(((!0u32)) as u32));
										v461 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
										v464 = lda_u32(add64(v461, cat_w(v457, R([vdupq_n_u32(0); 1]))), v452);
										v468 = add_r(add_r(v460, mul_r(v464, splat((1i64 as i32) as u32))), v426);
										v469 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v470 = add_r(v468, v469);
										v471 = fla((cx.fp as u64).wrapping_add(44800), 4);
										v472 = fla((cx.fp as u64).wrapping_add(38664), 32);
										v473 = ld_u32(((cx.fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v452, v473, |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v492, v493, v494) = (v452, v242, v470);
										'l47: loop {
											'b55: {
												v495 = any(&v492);
												if v495 {
													v548 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v549 = fla((cx.fp as u64).wrapping_add(45056), 4);
													v550 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, v548, v471, v549);
													v551 = bsl_r(v492, v550, v493);
													v552 = cne_r(v550, splat(0u32 as u32));
													v555 = and_r(v552, cne_r(v551, splat(4294967295u32 as u32)));
													v556 = and_r(v492, v555);
													v557 = any(&v556);
													if v557 {
														(v562, v563, v564) = (v556, splat(0u32 as u32), v494);
														'l57: loop {
															v565 = any(&v562);
															if v565 {
																v568 = clt_r(v563, v551);
																v569 = and_r(v562, v568);
																v570 = any(&v569);
																if v570 {
																	v573 = (((v151 as u64)) as *const u64).read_unaligned();
																	v575 = bsl_r(v569, add_r(v564, splat(1u32 as u32)), v564);
																	v577 = add64(splat64(v573 as u64), cat_w(v564, R([vdupq_n_u32(0); 1])));
																	v578 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
																	{ let i = words1(v564); stj_u8(v569, and_r(R(core::array::from_fn(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v563).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v573 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v570 {
																		v586 = bsl_r(v569, add_r(v563, splat(1u32 as u32)), v563);
																		(v562, v563, v564) = (v569, v586, v575);
																		continue 'l57;
																	} else {
																		(v492, v493, v494) = (v556, v551, v575);
																		continue 'l47;
																	}
																} else {
																	(v492, v493, v494) = (v556, v551, v564);
																	continue 'l47;
																}
															} else {
																(v492, v493, v494) = (v556, v551, v564);
																continue 'l47;
															}
														}
													} else {
														v497 = v551;
														break 'b55;
													}
												} else {
													v497 = v493;
													break 'b55;
												}
											}
											v498 = (((v151 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v452, 16);
											v500 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v501 = add_r(v500, splat(64u32 as u32));
											v502 = (!7u32);
											v504 = and_r(v501, splat(v502 as u32));
											v505 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v508 = lda_u32(add64(v505, cat_w(v501, R([vdupq_n_u32(0); 1]))), v452);
											v511 = add_r(v504, mul_r(v508, splat((8i64 as i32) as u32)));
											v512 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v515 = add_r(v511, mul_r(splat(8u32 as u32), add_r(v419, v512)));
											v517 = add64(splat64(v498 as u64), cat_w(v515, R([vdupq_n_u32(0); 1])));
											v518 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v515); stj_u64(v452, cat_w(add_r(add_r(v426, v518), v400), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v498 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v523 = (((v151 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v452, 16);
											v525 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v526 = add_r(v525, splat(72u32 as u32));
											v528 = and_r(v526, splat(v502 as u32));
											v529 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v532 = lda_u32(add64(v529, cat_w(v526, R([vdupq_n_u32(0); 1]))), v452);
											v535 = add_r(v528, mul_r(v532, splat((8i64 as i32) as u32)));
											v536 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v539 = add_r(v535, mul_r(splat(8u32 as u32), add_r(v419, v536)));
											{ let i = words1(v539); stj_u64(v452, v298, |j| ((0u64.wrapping_add((v523 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v543 = add_r(v206, v419);
											v544 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v546 = bsl_r(v452, add_r(v543, v544), splat(4294967295u32 as u32));
											(v477, v478) = (v546, v497);
											break 'b48;
										}
									} else {
										(v477, v478) = (splat(4294967295u32 as u32), v242);
										break 'b48;
									}
								}
								'b56: {
									{ let i = words1(a30); stj_u32(v248, v477, |j| ((0u64.wrapping_add((v234 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v481 = bic_r(v248, v451);
									v483 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, bsl_r(v481, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v484 = fla((cx.fp as u64).wrapping_add(44800), 4);
									v486 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, bsl_r(v481, splat(0u32 as u32), v400), a30, a31, a27);
									{ let i = words1(iota(0)); stj_u32(v248, splat(v486 as u32), |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v489 = and_r(v248, v104);
									v490 = any(&v489);
									if v490 {
										v589 = (words1(v206)[first(&v489) & 7] as u32);
										v590 = (words1(v419)[first(&v489) & 7] as u32);
										v591 = (words1(v433)[first(&v489) & 7] as u32);
										v592 = (words1(v426)[first(&v489) & 7] as u32);
										v593 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44800)) as *const u32).add(8 * r))));
										v594 = (((cx.fp as u64).wrapping_add(44800).wrapping_add(first(&v489) as u64 * 4)) as *const u32).read_unaligned();
										i579f34afdc9e7edf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v489, v151, v589, v590, v483, v591, v592, v594);
										break 'b56;
									} else {
										break 'b56;
									}
								}
								'b64: {
									v599 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v600 = v599;
									v601 = and_r(v248, v600);
									v602 = ld_u32(((cx.fp as u64).wrapping_add(38684)) as *const u8, iota(0), 32);
									v605 = and_r(v599, cne_r(v602, splat(4294967295u32 as u32)));
									v606 = and_r(v248, v605);
									v607 = any(&v606);
									if v607 {
										'b67: {
											v609 = fla((cx.fp as u64).wrapping_add(45056), 4);
											{ let i = words1(iota(0)); stj_u32(v606, v310, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v611 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38681)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v614 = and_r(ceq_r(v611, R([vdupq_n_u32(0); 1])), v316);
											v615 = and_r(v606, v614);
											v616 = bic_r(v606, v614);
											v617 = any(&v615);
											if v617 {
												v623 = fla((cx.fp as u64).wrapping_add(38656), 32);
												v624 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v615, splat64(v151 as u64), v623, v298);
												v625 = cne_r(v624, splat(4294967295u32 as u32));
												v626 = v625;
												v627 = and_r(v615, v626);
												v628 = add_r(v206, v419);
												v629 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v633 = and_r(v625, clt_r(v624, add_r(v628, v629)));
												v634 = bic_r(v615, v633);
												{ let i = words1(iota(0)); stj_u32(v615, bsl_r(v634, splat(0u32 as u32), v624), |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v639 = v624;
												break 'b67;
											} else {
												v639 = v478;
												break 'b67;
											}
										}
										v640 = and_r(v616, v342);
										v641 = bic_r(v616, v342);
										{ let i = words1(iota(0)); stj_u32(v640, v477, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v643 = and_r(v641, v322);
										v647 = ld_u32(base_on(&v643, 0u64.wrapping_add((v234 as u64))), ix_on(v643, v339), 4);
										{ let i = words1(iota(0)); stj_u32(v643, v647, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v649 = ld_u32(((cx.fp as u64).wrapping_add(38684)) as *const u8, iota(0), 32);
										v651 = add64(splat64(v169 as u64), cat_w(v649, R([vdupq_n_u32(0); 1])));
										v652 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
										{ let i = words1(v649); stj_u32(v606, v652, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v620 = v639;
										break 'b64;
									} else {
										v620 = v478;
										break 'b64;
									}
								}
								(v240, v241, v242) = (v248, v256, v620);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v106 {
					v655 = v101.wrapping_add(380u64);
					v656 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v105) as u64 * 176)) as *const u32).read_unaligned();
					(((v655 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v656)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13d8791caa1dfa60(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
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
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1409d908ee1dfccc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v89: R<1>;
	let mut v91: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v108: i32;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v117: u32;
	'b5: {
		v4 = k;
		v17 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			(v37, v38, v39, v40) = (v21, splat(0u32 as u32), splat(0u32 as u32), v20);
			'l7: loop {
				'b12: {
					v41 = any(&v37);
					if v41 {
						v49 = clt_r(v38, splat(v35 as u32));
						v50 = and_r(v37, v49);
						v51 = any(&v50);
						if v51 {
							'b17: {
								v55 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v56 = mul_r(splat(4u32 as u32), v38);
								v61 = ld_u32((0u64.wrapping_add((v55 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v50, v56), 1);
								v62 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v61.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v63 = v62;
								v64 = and_r(v50, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v64, a0, a1, a2, a3, v38, a4);
									v69 = bsl_r(v64, v68, v62);
									v72 = v69;
									break 'b17;
								} else {
									v72 = v62;
									break 'b17;
								}
							}
							v73 = v72;
							v74 = and_r(v50, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v39);
							v76 = orr_r(v40, v74);
							v77 = bic_r(v50, v76);
							v78 = any(&v77);
							if v78 {
								v81 = bsl_r(v77, add_r(v38, splat(1u32 as u32)), v38);
								(v37, v38, v39, v40) = (v77, v81, v75, v76);
								continue 'l7;
							} else {
								(v43, v44) = (v76, v75);
								break 'b12;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b12;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b12;
					}
				}
				v45 = bic_r(v21, v43);
				v46 = any(&v45);
				if v46 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v46 {
									if ((0u32 < a4)) {
										v91 = 0u32;
										'l28: loop {
											v92 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, a1, a2);
											v93 = fla((cx.fp as u64).wrapping_add(14592), 80);
											ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, v92);
											v95 = fla((cx.fp as u64).wrapping_add(26624), 80);
											cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v45, 80);
											v97 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, v93, a2, splat(v91 as u32));
											i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a5, a6, v91, v97);
											if v46 {
												v117 = v91.wrapping_add(1u32);
												if v46 {
													if ((v117 < a4)) {
														v91 = v117;
														continue 'l28;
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
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v100 = ((-1i64 as i32) as u32);
							v102 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v107 = a5.wrapping_add(((v102.wrapping_add(((4u32.wrapping_mul(a6) as u64))) as u64)));
							v108 = (v100 as i32);
							(((v107 as u64)) as *mut i32).write_unaligned(v108);
							i3ae446f30571e074(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v45, a5, a6, v108);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v89 = bsl_r(v45, splat(1u32 as u32), v44);
					v31 = v89;
					break 'b5;
				} else {
					v31 = v44;
					break 'b5;
				}
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14288d52ab0b1484(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ib64bd6c0a412a1cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i143e68f70fe07f8b(cx: Cx) {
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
	i1208d11b914d03c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14416c0d0f736f1b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(8u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14537368efc8f80e(cx: Cx) {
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
	i240587541699fb9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

