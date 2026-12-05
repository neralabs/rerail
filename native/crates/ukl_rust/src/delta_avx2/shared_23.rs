//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62a3e63d310d5879(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62c61eee2adcb264(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = i5bc938885261f529(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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
					v53 = i465b020255b8fd47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = i465b020255b8fd47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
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

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62fdce03765a643c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i94836e6571dfd66a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i04f4c652a37aa67a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i633d704f64bfeba3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (((v14 as u64)) as *const u64).read_unaligned();
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v30 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v30 < v28)) {
			v35 = v28;
			break 'b3;
		} else {
			v35 = 0u32;
			break 'b3;
		}
	}
	return v35;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i637fae07d11b51ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v15 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v37 = 1u32;
			break 'b3;
		}
	}
	return v37;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6382101f71d4316a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v101: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v103: R<1>;
	let mut v119: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = ib2706191691b4dcd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ib346c70fdbbbe4cd(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = i4810f7e70311a7df(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v37, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v46 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, a0, v44, and_r(v25, splat(1023u32 as u32)), 8u32);
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<1, 2>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = i147ff2d482b1decb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, 1u32, v97);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v119 = bsl_r(v114, add_r(v97, splat(1u32 as u32)), v97);
									(v96, v97, v98) = (v114, v119, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<1, 2>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6439c6ce2d3409c7(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i644b584957be9d9f(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64c5797cf552a0bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	i5ac292996eca108b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 168);
	core::ptr::copy((v56 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64cda75132e2cb7e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v61: R<1>;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v36 = bsl_r(v21, splat(v35 as u32), v23);
						v38 = clt_r(v22, v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v46 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v22), splat(0u32 as u32))));
							v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v39, v46), 1);
							v50 = bsl_r(v39, v49, v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, v22, v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v61 = bsl_r(v56, add_r(v22, splat(1u32 as u32)), v22);
								(v21, v22, v23, v24, v25, v26) = (v56, v61, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e124c7e43476ee(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
		v12 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, v10);
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(340u64 as u64));
			v21 = cgt_r(v12, v10);
			v22 = bic_r(v16, v21);
			{ let a = l64(v19); let xs = words1(sub_r(v13, bsl_r(v22, v10, v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v7, v6);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64f2ca01566bcf6c(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<1>;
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
				v23 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v7, a0);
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

/// `own_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6501c27f84d4eb11(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6506de3b58ac4443(cx: Cx) {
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
	ib8666c1257d3b07f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i654d746c86b43263(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	v1 = k;
	v16 = 0u32;
	v18 = R([vdupq_n_u32(0); 1]);
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = i055688d7959e4c0b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v16 as u32), v18);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = if79f7c496fe3e0db(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i659dbfae35648758(cx: Cx, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65f3c54f37a796f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: bool;
	let mut v224: R<1>;
	let mut v236: u64;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v229: R<1>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: u32;
	let mut v258: bool;
	let mut v261: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v267: bool;
	let mut v276: R<1>;
	let mut v278: u32;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v304: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v867: bool;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v311: R<1>;
	let mut v312: u32;
	let mut v313: u64;
	let mut v315: u32;
	let mut v316: bool;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v346: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v869: R<2>;
	let mut v328: R<1>;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v355: u32;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v348: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v331: u32;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: u32;
	let mut v373: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v884: bool;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v430: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v886: R<1>;
	let mut v1037: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v435: bool;
	let mut v431: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v1039: R<1>;
	let mut v387: u32;
	let mut v393: u32;
	let mut v394: bool;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v913: R<1>;
	let mut v932: R<1>;
	let mut v936: R<1>;
	let mut v937: R<2>;
	let mut v938: u32;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v945: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<2>;
	let mut v948: R<1>;
	let mut v949: R<2>;
	let mut v1049: u32;
	let mut v1050: u32;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v444: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v956: bool;
	let mut v950: bool;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1055: bool;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<2>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v414: u32;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v466: bool;
	let mut v918: u32;
	let mut v919: u32;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v1027: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v1096: bool;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v1083: R<1>;
	let mut v1067: u32;
	let mut v1068: R<1>;
	let mut v1073: R<1>;
	let mut v1075: R<2>;
	let mut v1079: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: bool;
	let mut v1098: R<2>;
	let mut v425: R<1>;
	let mut v480: u32;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v489: u32;
	let mut v494: u32;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v500: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v929: R<1>;
	let mut v971: R<1>;
	let mut v973: R<1>;
	let mut v976: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v509: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v1113: bool;
	let mut v1248: u64;
	let mut v1249: u64;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v605: R<1>;
	let mut v606: u64;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v981: u32;
	let mut v982: u32;
	let mut v984: R<1>;
	let mut v987: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: bool;
	let mut v1115: R<1>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v526: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v1130: u32;
	let mut v1131: u32;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: bool;
	let mut v1116: R<1>;
	let mut v1118: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v531: bool;
	let mut v595: R<1>;
	let mut v617: u64;
	let mut v618: bool;
	let mut v997: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1007: R<1>;
	let mut v1008: R<2>;
	let mut v1138: u32;
	let mut v1139: bool;
	let mut v1141: R<1>;
	let mut v1144: R<1>;
	let mut v1156: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<2>;
	let mut v1162: u32;
	let mut v1163: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1169: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: R<2>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<2>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v622: R<1>;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1019: R<2>;
	let mut v1009: R<1>;
	let mut v1010: bool;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: bool;
	let mut v1184: bool;
	let mut v1176: bool;
	let mut v591: R<1>;
	let mut v549: u32;
	let mut v550: u64;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v1023: R<1>;
	let mut v1153: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: bool;
	let mut v1245: R<1>;
	let mut v559: u32;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v562: R<1>;
	let mut v631: bool;
	let mut v1192: u32;
	let mut v1193: u32;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: bool;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v1200: u32;
	let mut v1201: bool;
	let mut v1202: R<1>;
	let mut v1205: R<1>;
	let mut v568: bool;
	let mut v650: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v633: R<1>;
	let mut v636: u32;
	let mut v641: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: R<1>;
	let mut v1209: R<1>;
	let mut v1210: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v659: R<1>;
	let mut v671: bool;
	let mut v1213: u32;
	let mut v1214: R<1>;
	let mut v1219: R<1>;
	let mut v1221: R<2>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<2>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v1237: R<1>;
	let mut v1238: bool;
	let mut v683: u32;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: u32;
	let mut v692: u32;
	let mut v697: u32;
	let mut v698: R<1>;
	let mut v699: u32;
	let mut v703: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v1241: R<1>;
	let mut v713: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: u32;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v736: bool;
	let mut v854: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v850: R<1>;
	let mut v749: u32;
	let mut v750: u32;
	let mut v751: R<1>;
	let mut v752: u32;
	let mut v753: u32;
	let mut v755: R<1>;
	let mut v760: u32;
	let mut v761: u64;
	let mut v763: u32;
	let mut v764: bool;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v773: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v791: R<1>;
	let mut v795: R<1>;
	let mut v799: R<1>;
	let mut v801: R<2>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v837: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v822: R<1>;
	let mut v826: R<1>;
	let mut v828: R<1>;
	let mut v846: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b25: {
									v212 = (words1(v192)[first(&v208) & 7] as u32);
									v213 = ie31207bd53bd36bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									if ((v213 != 4294967295u32)) {
										v217 = i207ca7650a61b5db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										if v217 {
											v221 = bsl_r(v208, add_r(v193, splat(1u32 as u32)), v193);
											v224 = v221;
											break 'b25;
										} else {
											v224 = v193;
											break 'b25;
										}
									} else {
										v224 = v193;
										break 'b25;
									}
								}
								v225 = bic_r(v208, v149);
								v226 = any(&v225);
								if v226 {
									v229 = bsl_r(v225, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v225, v229, v224);
									continue 'l13;
								} else {
									v196 = v224;
									break 'b18;
								}
							} else {
								v196 = v193;
								break 'b18;
							}
						} else {
							v196 = v193;
							break 'b18;
						}
					}
					'b26: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v236 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 7] as u64);
							v237 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v236);
							v239 = bsl_r(v203, splat(if ((!v237)) { u32::MAX } else { 0 }), v201);
							v242 = v239;
							break 'b26;
						} else {
							v242 = v201;
							break 'b26;
						}
					}
					v243 = v242;
					v244 = and_r(v150, v243);
					v245 = orr_r(v149, v244);
					v246 = bic_r(v150, v245);
					v247 = any(&v246);
					if v247 {
						'b33: {
							v249 = (((v178 as u64)) as *const u32).read_unaligned();
							v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v246, v87, v249);
							v252 = (((v250.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v253 = (v252 != 0u32);
							if v253 {
								v257 = (((v250.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v258 = (v257 == 0u32);
								v261 = v258;
								break 'b33;
							} else {
								v261 = v253;
								break 'b33;
							}
						}
						'b38: {
							if v261 {
								'b40: {
									if v247 {
										(v269, v270, v271, v272, v273, v274) = (v246, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l39: loop {
											'b48: {
												v276 = add_r(splat(v174.wrapping_mul(8u32) as u32), v270);
												v278 = (((base_on(&v269, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v281 = add_r(add_r(splat(v278 as u32), mul_r(splat(128u32 as u32), v276)), splat(8u32 as u32));
												v284 = ld_u32(base_on(&v269, 0u64.wrapping_add((v165 as u64))), ix_on(v269, v281), 1);
												v286 = bsl_r(v269, cne_r(v284, splat(0u32 as u32)), v271);
												v287 = (words1(v286)[first(&v269) & 7] != 0);
												if ((!v287)) {
													(v297, v298, v299) = (v272, v273, v274);
													break 'b48;
												} else {
													v304 = any(&v269);
													if v304 {
														v306 = bsl_r(v269, splat(if true { u32::MAX } else { 0 }), v272);
														v307 = add_r(splat(5u32 as u32), v270);
														v311 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v269, v307), 4);
														v312 = (words1(v311)[first(&v269) & 7] as u32);
														v313 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v269, v87, v312);
														v315 = (((v313.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v316 = (v315 == 810440018u32);
														v317 = bsl_r(v269, splat(if v316 { u32::MAX } else { 0 }), v273);
														v318 = v316;
														if v318 {
															v322 = (((v313.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v324 = bsl_r(v269, add_r(v274, splat(v322 as u32)), v274);
															(v297, v298, v299) = (v306, v317, v324);
															break 'b48;
														} else {
															(v297, v298, v299) = (v306, v317, v274);
															break 'b48;
														}
													} else {
														(v297, v298, v299) = (v272, v273, v274);
														break 'b48;
													}
												}
											}
											v300 = bic_r(v269, v245);
											v301 = any(&v300);
											if v301 {
												v328 = bsl_r(v300, add_r(v270, splat(1u32 as u32)), v270);
												if v301 {
													v331 = (words1(v328)[first(&v300) & 7] as u32);
													if ((v331 < 8u32)) {
														(v269, v270, v271, v272, v273, v274) = (v300, v328, v286, v297, v298, v299);
														continue 'l39;
													} else {
														(v290, v291) = (v299, v297);
														break 'b40;
													}
												} else {
													(v290, v291) = (v299, v297);
													break 'b40;
												}
											} else {
												(v290, v291) = (v299, v297);
												break 'b40;
											}
										}
									} else {
										(v290, v291) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b40;
									}
								}
								v292 = bic_r(v246, v245);
								v293 = any(&v292);
								if v293 {
									(v339, v340, v341, v342, v343, v344, v345) = (v292, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v290);
									'l51: loop {
										'b67: {
											v346 = any(&v339);
											if v346 {
												v355 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v356 = bsl_r(v339, splat(v355 as u32), v341);
												v357 = v355;
												v359 = clt_r(v340, splat(v357 as u32));
												v360 = and_r(v339, v359);
												v361 = any(&v360);
												if v361 {
													'b80: {
														v364 = mul_r(splat(8u32 as u32), v340);
														v367 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v364, splat(4u32 as u32))));
														v370 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v360, v367), 1);
														v371 = bsl_r(v360, v370, v342);
														v372 = (words1(v371)[first(&v360) & 7] as u32);
														v373 = (v372 != 4294967295u32);
														if v373 {
															v378 = bsl_r(v360, splat(if ((v372.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v373 { u32::MAX } else { 0 }));
															v381 = v378;
															break 'b80;
														} else {
															v381 = splat(if v373 { u32::MAX } else { 0 });
															break 'b80;
														}
													}
													'b99: {
														v382 = v381;
														v383 = and_r(v360, v382);
														v384 = any(&v383);
														if v384 {
															v387 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v393 = (((v165.wrapping_add(((v387.wrapping_add(128u32.wrapping_mul(v372)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v394 = (v393 != 0u32);
															v395 = bsl_r(v383, splat(if v394 { u32::MAX } else { 0 }), v343);
															v396 = v394;
															v397 = bsl_r(v383, splat(if v396 { u32::MAX } else { 0 }), v381);
															(v400, v401) = (v397, v395);
															break 'b99;
														} else {
															(v400, v401) = (v381, v343);
															break 'b99;
														}
													}
													'b123: {
														v402 = v400;
														v403 = and_r(v360, v402);
														v404 = any(&v403);
														if v404 {
															v408 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v364, splat(2u32 as u32))));
															v411 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v403, v408), 1);
															v412 = bsl_r(v403, v411, v344);
															v413 = (words1(v412)[first(&v403) & 7] as u32);
															v414 = i47d7d5225f883966(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v403, v87, v413);
															v416 = bsl_r(v403, add_r(v345, splat(v414 as u32)), v345);
															(v419, v420) = (v412, v416);
															break 'b123;
														} else {
															(v419, v420) = (v344, v345);
															break 'b123;
														}
													}
													v421 = bic_r(v360, v245);
													v422 = any(&v421);
													if v422 {
														v425 = bsl_r(v421, add_r(v340, splat(1u32 as u32)), v340);
														(v339, v340, v341, v342, v343, v344, v345) = (v421, v425, v356, v371, v401, v419, v420);
														continue 'l51;
													} else {
														v348 = v420;
														break 'b67;
													}
												} else {
													v348 = v345;
													break 'b67;
												}
											} else {
												v348 = v345;
												break 'b67;
											}
										}
										'b82: {
											v349 = bic_r(v292, v245);
											v350 = v291;
											v351 = and_r(v349, v350);
											v352 = any(&v351);
											if v352 {
												(v433, v434) = (v351, splat(16u32 as u32));
												'l81: loop {
													'b102: {
														v435 = any(&v433);
														if v435 {
															v448 = clt_r(v434, mul_r(splat(2u32 as u32), v348));
															v449 = and_r(v433, v448);
															v450 = any(&v449);
															if v450 {
																v454 = bsl_r(v449, mul_r(v434, splat(2u32 as u32)), v434);
																v455 = bic_r(v449, v245);
																(v433, v434) = (v455, v454);
																continue 'l81;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v437 = bic_r(v351, v245);
													v439 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v434));
													v440 = (words1(v439)[first(&v437) & 7] as u32);
													v442 = v440.wrapping_add(4u32).wrapping_add(160u32);
													v444 = (((base_on(&v437, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v458, v459, v460, v461, v462, v463, v464, v465) = (v437, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v442 as u32));
													'l112: loop {
														'b139: {
															v466 = any(&v458);
															if v466 {
																v474 = clt_r(v459, splat(v444 as u32));
																v475 = and_r(v458, v474);
																v476 = any(&v475);
																if v476 {
																	v480 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v482 = add_r(splat(v480 as u32), mul_r(splat(4u32 as u32), v459));
																	v485 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v475, v482), 1);
																	v486 = bsl_r(v475, v485, v460);
																	v487 = (words1(v486)[first(&v475) & 7] as u32);
																	v489 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v494 = (((v156.wrapping_add(((v489.wrapping_add(4u32.wrapping_mul(v487)) as u64))) as u64)) as *const u32).read_unaligned();
																	v495 = bsl_r(v475, splat(v494 as u32), v461);
																	v496 = v494;
																	v500 = (((v156.wrapping_add(((v496.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v503, v504, v505, v506, v507, v508) = (v475, splat(1u32 as u32), v462, v463, v464, v465);
																	'l147: loop {
																		'b164: {
																			v509 = any(&v503);
																			if v509 {
																				v519 = clt_r(v504, splat(v500 as u32));
																				v520 = and_r(v503, v519);
																				v521 = any(&v520);
																				if v521 {
																					'b182: {
																						v524 = (words1(v459)[first(&v520) & 7] as u32);
																						v525 = (words1(v504)[first(&v520) & 7] as u32);
																						v526 = i2c4b4598ae6ec4f6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525);
																						if ((v526 == 0u32)) {
																							(v536, v537, v538, v539) = (v505, v506, v507, v508);
																							break 'b182;
																						} else {
																							v531 = i76735dc93aa4e253(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v156, v165, v174, v524, v525, v526);
																							if ((!v531)) {
																								(v536, v537, v538, v539) = (v505, v506, v507, v508);
																								break 'b182;
																							} else {
																								if v521 {
																									'b212: {
																										v549 = (((v101.wrapping_add((((5u32.wrapping_add(((v526.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v550 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v520, v87, v549);
																										v552 = (((v550.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										v553 = (v552 == 810440018u32);
																										v554 = bsl_r(v520, splat(if v553 { u32::MAX } else { 0 }), v505);
																										v555 = v553;
																										if v555 {
																											v559 = (((v550.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v560 = bsl_r(v520, splat(v559 as u32), v506);
																											v564 = v560;
																											break 'b212;
																										} else {
																											v562 = bsl_r(v520, splat(0u32 as u32), v506);
																											v564 = v562;
																											break 'b212;
																										}
																									}
																									(v566, v567) = (v520, splat(16u32 as u32));
																									'l217: loop {
																										'b231: {
																											v568 = any(&v566);
																											if v568 {
																												v580 = clt_r(v567, mul_r(splat(2u32 as u32), v564));
																												v581 = and_r(v566, v580);
																												v582 = any(&v581);
																												if v582 {
																													v586 = bsl_r(v581, mul_r(v567, splat(2u32 as u32)), v567);
																													v587 = bic_r(v581, v245);
																													(v566, v567) = (v587, v586);
																													continue 'l217;
																												} else {
																													break 'b231;
																												}
																											} else {
																												break 'b231;
																											}
																										}
																										v570 = bic_r(v520, v245);
																										v572 = bsl_r(v570, add_r(v507, splat(1u32 as u32)), v507);
																										v576 = bsl_r(v570, add_r(v508, mul_r(splat(4u32 as u32), add_r(v567, v564))), v508);
																										(v536, v537, v538, v539) = (v554, v564, v572, v576);
																										break 'b182;
																									}
																								} else {
																									(v536, v537, v538, v539) = (v505, v506, v507, v508);
																									break 'b182;
																								}
																							}
																						}
																					}
																					v540 = bic_r(v520, v245);
																					v541 = any(&v540);
																					if v541 {
																						v591 = bsl_r(v540, add_r(v504, splat(1u32 as u32)), v504);
																						(v503, v504, v505, v506, v507, v508) = (v540, v591, v536, v537, v538, v539);
																						continue 'l147;
																					} else {
																						(v511, v512, v513, v514) = (v536, v537, v538, v539);
																						break 'b164;
																					}
																				} else {
																					(v511, v512, v513, v514) = (v505, v506, v507, v508);
																					break 'b164;
																				}
																			} else {
																				(v511, v512, v513, v514) = (v505, v506, v507, v508);
																				break 'b164;
																			}
																		}
																		v515 = bic_r(v475, v245);
																		v516 = any(&v515);
																		if v516 {
																			v595 = bsl_r(v515, add_r(v459, splat(1u32 as u32)), v459);
																			(v458, v459, v460, v461, v462, v463, v464, v465) = (v515, v595, v486, v495, v511, v512, v513, v514);
																			continue 'l112;
																		} else {
																			(v468, v469) = (v513, v514);
																			break 'b139;
																		}
																	}
																} else {
																	(v468, v469) = (v464, v465);
																	break 'b139;
																}
															} else {
																(v468, v469) = (v464, v465);
																break 'b139;
															}
														}
														v470 = bic_r(v437, v245);
														v471 = any(&v470);
														if v471 {
															'b165: {
																v599 = cgt_r(v468, splat(8u32 as u32));
																v600 = and_r(v470, v599);
																v601 = any(&v600);
																if v601 {
																	{ let a = [(v250.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v600); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v606 = v112.wrapping_add(360u64);
																	(((v606 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v609 = orr_r(v245, v600);
																	v612 = v609;
																	break 'b165;
																} else {
																	v612 = v245;
																	break 'b165;
																}
															}
															v613 = bic_r(v470, v612);
															v614 = any(&v613);
															if v614 {
																v617 = (l64(cat_w(v469, R([vdupq_n_u32(0); 1])))[first(&v613) & 7] as u64);
																v618 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v112, 15u32, v617);
																if ((!v618)) {
																	v622 = orr_r(v612, v613);
																	v430 = v622;
																	break 'b82;
																} else {
																	if v614 {
																		v625 = (((v181 as u64)) as *const u32).read_unaligned();
																		v626 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v613, v87, v625);
																		(v629, v630) = (v613, splat(0u32 as u32));
																		'l209: loop {
																			'b220: {
																				v631 = any(&v629);
																				if v631 {
																					v644 = clt_r(v630, v434);
																					v645 = and_r(v629, v644);
																					v646 = any(&v645);
																					if v646 {
																						v650 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v630));
																						{ let i = words1(v650); stj_u32(v645, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v654 = bic_r(v645, v612);
																						v655 = any(&v654);
																						if v655 {
																							v659 = bsl_r(v654, add_r(v630, splat(1u32 as u32)), v630);
																							(v629, v630) = (v654, v659);
																							continue 'l209;
																						} else {
																							break 'b220;
																						}
																					} else {
																						break 'b220;
																					}
																				} else {
																					break 'b220;
																				}
																			}
																			v633 = bic_r(v613, v612);
																			if any(&v633) { (((v626.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v633)] as u32)); }
																			v636 = (words1(v439)[first(&v633) & 7] as u32);
																			if any(&v633) { (((v626.wrapping_add(((v636 as u64))) as u64)) as *mut u32).write_unaligned((words1(v468)[last(&v633)] as u32)); }
																			v641 = v636.wrapping_add(4u32).wrapping_add(160u32);
																			(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v633, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v641 as u32));
																			'l226: loop {
																				'b237: {
																					v671 = any(&v662);
																					if v671 {
																						v677 = clt_r(v663, splat(v444 as u32));
																						v678 = and_r(v662, v677);
																						v679 = any(&v678);
																						if v679 {
																							v683 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																							v685 = add_r(splat(v683 as u32), mul_r(splat(4u32 as u32), v663));
																							v688 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v678, v685), 1);
																							v689 = bsl_r(v678, v688, v664);
																							v690 = (words1(v689)[first(&v678) & 7] as u32);
																							v692 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v697 = (((v156.wrapping_add(((v692.wrapping_add(4u32.wrapping_mul(v690)) as u64))) as u64)) as *const u32).read_unaligned();
																							v698 = bsl_r(v678, splat(v697 as u32), v665);
																							v699 = v697;
																							v703 = (((v156.wrapping_add(((v699.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v706, v707, v708, v709, v710, v711, v712) = (v678, splat(1u32 as u32), v666, v667, v668, v669, v670);
																							'l240: loop {
																								'b247: {
																									v713 = any(&v706);
																									if v713 {
																										v724 = clt_r(v707, splat(v703 as u32));
																										v725 = and_r(v706, v724);
																										v726 = any(&v725);
																										if v726 {
																											'b252: {
																												v729 = (words1(v663)[first(&v725) & 7] as u32);
																												v730 = (words1(v707)[first(&v725) & 7] as u32);
																												v731 = i2c4b4598ae6ec4f6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730);
																												if ((v731 == 0u32)) {
																													(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																													break 'b252;
																												} else {
																													v736 = i76735dc93aa4e253(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v156, v165, v174, v729, v730, v731);
																													if ((!v736)) {
																														(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																														break 'b252;
																													} else {
																														if v726 {
																															'b261: {
																																v749 = v731.wrapping_sub(1u32);
																																v750 = (v749 & 255u32);
																																v751 = bsl_r(v725, v439, v708);
																																v752 = (words1(v751)[first(&v725) & 7] as u32);
																																v753 = v752.wrapping_add(4u32);
																																v755 = add_r(splat(v753 as u32), mul_r(splat(20u32 as u32), v709));
																																v760 = (((v101.wrapping_add((((5u32.wrapping_add(v750) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v761 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v725, v87, v760);
																																v763 = (((v761.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																v764 = (v763 == 810440018u32);
																																v765 = bsl_r(v725, splat(if v764 { u32::MAX } else { 0 }), v710);
																																v766 = v764;
																																if v766 {
																																	v770 = (((v761.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v771 = bsl_r(v725, splat(v770 as u32), v711);
																																	v775 = v771;
																																	break 'b261;
																																} else {
																																	v773 = bsl_r(v725, splat(0u32 as u32), v711);
																																	v775 = v773;
																																	break 'b261;
																																}
																															}
																															(v777, v778) = (v725, splat(16u32 as u32));
																															'l262: loop {
																																'b267: {
																																	v779 = any(&v777);
																																	if v779 {
																																		v808 = clt_r(v778, mul_r(splat(2u32 as u32), v775));
																																		v809 = and_r(v777, v808);
																																		v810 = any(&v809);
																																		if v810 {
																																			v814 = bsl_r(v809, mul_r(v778, splat(2u32 as u32)), v778);
																																			v815 = bic_r(v809, v612);
																																			(v777, v778) = (v815, v814);
																																			continue 'l262;
																																		} else {
																																			break 'b267;
																																		}
																																	} else {
																																		break 'b267;
																																	}
																																}
																																v781 = bic_r(v725, v612);
																																v782 = add_r(v755, splat(0u32 as u32));
																																{ let i = words1(v782); stj_u32(v781, splat(v750 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v786 = add_r(v755, splat(4u32 as u32));
																																v788 = add64(splat64(v626 as u64), cat_w(v786, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v786); stj_u32(v781, splat(v749.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v791 = add_r(v755, splat(8u32 as u32));
																																{ let i = words1(v791); stj_u32(v781, v778, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v795 = add_r(v755, splat(12u32 as u32));
																																{ let i = words1(v795); stj_u32(v781, v712, |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v799 = add_r(v755, splat(16u32 as u32));
																																v801 = add64(splat64(v626 as u64), cat_w(v799, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v799); stj_u32(v781, add_r(v712, mul_r(splat(4u32 as u32), v778)), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v818, v819) = (v781, splat(0u32 as u32));
																																'l268: loop {
																																	'b273: {
																																		v820 = any(&v818);
																																		if v820 {
																																			v831 = clt_r(v819, v778);
																																			v832 = and_r(v818, v831);
																																			v833 = any(&v832);
																																			if v833 {
																																				v837 = add_r(v712, mul_r(splat(4u32 as u32), v819));
																																				{ let i = words1(v837); stj_u32(v832, splat(0u32 as u32), |j| ((0u64.wrapping_add((v626 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v841 = bic_r(v832, v612);
																																				v842 = any(&v841);
																																				if v842 {
																																					v846 = bsl_r(v841, add_r(v819, splat(1u32 as u32)), v819);
																																					(v818, v819) = (v841, v846);
																																					continue 'l268;
																																				} else {
																																					break 'b273;
																																				}
																																			} else {
																																				break 'b273;
																																			}
																																		} else {
																																			break 'b273;
																																		}
																																	}
																																	v822 = bic_r(v781, v612);
																																	v826 = bsl_r(v822, add_r(v712, mul_r(splat(4u32 as u32), add_r(v778, v775))), v712);
																																	v828 = bsl_r(v822, add_r(v709, splat(1u32 as u32)), v709);
																																	(v741, v742, v743, v744, v745) = (v751, v828, v765, v775, v826);
																																	break 'b252;
																																}
																															}
																														} else {
																															(v741, v742, v743, v744, v745) = (v708, v709, v710, v711, v712);
																															break 'b252;
																														}
																													}
																												}
																											}
																											v746 = bic_r(v725, v612);
																											v747 = any(&v746);
																											if v747 {
																												v850 = bsl_r(v746, add_r(v707, splat(1u32 as u32)), v707);
																												(v706, v707, v708, v709, v710, v711, v712) = (v746, v850, v741, v742, v743, v744, v745);
																												continue 'l240;
																											} else {
																												(v715, v716, v717, v718, v719) = (v741, v742, v743, v744, v745);
																												break 'b247;
																											}
																										} else {
																											(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																											break 'b247;
																										}
																									} else {
																										(v715, v716, v717, v718, v719) = (v708, v709, v710, v711, v712);
																										break 'b247;
																									}
																								}
																								v720 = bic_r(v678, v612);
																								v721 = any(&v720);
																								if v721 {
																									v854 = bsl_r(v720, add_r(v663, splat(1u32 as u32)), v663);
																									(v662, v663, v664, v665, v666, v667, v668, v669, v670) = (v720, v854, v689, v698, v715, v716, v717, v718, v719);
																									continue 'l226;
																								} else {
																									break 'b237;
																								}
																							}
																						} else {
																							break 'b237;
																						}
																					} else {
																						break 'b237;
																					}
																				}
																				v673 = bic_r(v633, v612);
																				v674 = any(&v673);
																				if v674 {
																					(((v250.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v434)[last(&v673)] as u32));
																					v430 = v612;
																					break 'b82;
																				} else {
																					v430 = v612;
																					break 'b82;
																				}
																			}
																		}
																	} else {
																		v430 = v612;
																		break 'b82;
																	}
																}
															} else {
																v430 = v612;
																break 'b82;
															}
														} else {
															v430 = v245;
															break 'b82;
														}
													}
												}
											} else {
												v430 = v245;
												break 'b82;
											}
										}
										v431 = bic_r(v349, v430);
										(v265, v266) = (v431, v430);
										break 'b38;
									}
								} else {
									(v265, v266) = (v292, v245);
									break 'b38;
								}
							} else {
								(v265, v266) = (v246, v245);
								break 'b38;
							}
						}
						v267 = any(&v265);
						if v267 {
							(v863, v864, v865, v866) = (v265, splat(0u32 as u32), splat(v54 as u32), splat64(0u64 as u64));
							'l47: loop {
								'b62: {
									v867 = any(&v863);
									if v867 {
										v874 = clt_r(v864, splat(8u32 as u32));
										v875 = and_r(v863, v874);
										v876 = any(&v875);
										if v876 {
											(v881, v882, v883) = (v875, splat(0u32 as u32), splat(0u32 as u32));
											'l68: loop {
												'b85: {
													v884 = any(&v881);
													if v884 {
														v896 = clt_r(v882, splat(v176 as u32));
														v897 = and_r(v881, v896);
														v898 = any(&v897);
														if v898 {
															'b103: {
																v901 = if1a7144c9a0eae15(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v897, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v882, v172, v174);
																v902 = cne_r(v901, splat(4294967295u32 as u32));
																v903 = v902;
																v904 = and_r(v897, v903);
																v905 = any(&v904);
																if v905 {
																	v908 = icbd5756df0915fdd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v904, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v882, v172);
																	v910 = bsl_r(v904, ceq_r(v908, v864), v902);
																	v913 = v910;
																	break 'b103;
																} else {
																	v913 = v902;
																	break 'b103;
																}
															}
															'b126: {
																v914 = v913;
																v915 = and_r(v897, v914);
																v916 = any(&v915);
																if v916 {
																	v918 = (words1(v901)[first(&v915) & 7] as u32);
																	v919 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v171, v918);
																	v921 = bsl_r(v915, add_r(v883, splat(v919 as u32)), v883);
																	v924 = v921;
																	break 'b126;
																} else {
																	v924 = v883;
																	break 'b126;
																}
															}
															v925 = bic_r(v897, v266);
															v926 = any(&v925);
															if v926 {
																v929 = bsl_r(v925, add_r(v882, splat(1u32 as u32)), v882);
																(v881, v882, v883) = (v925, v929, v924);
																continue 'l68;
															} else {
																v886 = v924;
																break 'b85;
															}
														} else {
															v886 = v883;
															break 'b85;
														}
													} else {
														v886 = v883;
														break 'b85;
													}
												}
												'b105: {
													v887 = bic_r(v875, v266);
													v889 = ceq_r(v886, splat(0u32 as u32));
													v890 = and_r(v887, v889);
													v891 = bic_r(v887, v890);
													v892 = bic_r(v891, v266);
													v893 = any(&v892);
													if v893 {
														v932 = add_r(splat(5u32 as u32), v864);
														v936 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v892, v932), 4);
														v937 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v87, v936);
														v938 = (words1(v886)[first(&v892) & 7] as u32);
														v939 = i64e124c7e43476ee(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v892, v937, v938);
														v941 = ceq_r(v939, splat(4294967295u32 as u32));
														v942 = and_r(v892, v941);
														v943 = bic_r(v892, v941);
														v945 = bsl_r(v943, v939, bsl_r(v942, splat(268435455u32 as u32), v865));
														(v952, v953, v954, v955) = (v892, splat(0u32 as u32), v945, v866);
														'l104: loop {
															v956 = any(&v952);
															if v956 {
																v959 = clt_r(v953, splat(v176 as u32));
																v960 = and_r(v952, v959);
																v961 = any(&v960);
																if v961 {
																	'b150: {
																		v964 = if1a7144c9a0eae15(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v960, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v953, v172, v174);
																		v965 = ceq_r(v964, splat(4294967295u32 as u32));
																		v966 = v965;
																		v967 = bic_r(v960, v966);
																		v968 = any(&v967);
																		if v968 {
																			v971 = icbd5756df0915fdd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v953, v172);
																			v973 = bsl_r(v967, cne_r(v971, v864), v965);
																			v976 = v973;
																			break 'b150;
																		} else {
																			v976 = v965;
																			break 'b150;
																		}
																	}
																	'b166: {
																		v977 = v976;
																		v978 = bic_r(v960, v977);
																		v979 = any(&v978);
																		if v979 {
																			v981 = (words1(v964)[first(&v978) & 7] as u32);
																			v982 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v978, v171, v981);
																			v984 = bsl_r(v978, splat(if ((v982 == 0u32)) { u32::MAX } else { 0 }), v976);
																			v987 = v984;
																			break 'b166;
																		} else {
																			v987 = v976;
																			break 'b166;
																		}
																	}
																	'b189: {
																		v988 = v987;
																		v989 = and_r(v960, v988);
																		v990 = bic_r(v960, v989);
																		v991 = bic_r(v990, v266);
																		v992 = any(&v991);
																		if v992 {
																			v997 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v964), splat(3u32 as u32))));
																			{ let i = words1(v997); stj_u32(v991, v954, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1002 = cne_r(v954, splat(268435455u32 as u32));
																			v1003 = and_r(v991, v1002);
																			v1004 = any(&v1003);
																			if v1004 {
																				v1012 = (words1(v964)[first(&v1003) & 7] as u32);
																				v1013 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1003, v171, v1012);
																				v1015 = bsl_r(v1003, add_r(v954, splat(v1013 as u32)), v954);
																				v1016 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1003, v171, v1012);
																				v1019 = bsl_w(v1003, add64(v955, splat64(((v1016 as u64)) as u64)), v955);
																				(v1007, v1008) = (v1015, v1019);
																				break 'b189;
																			} else {
																				(v1007, v1008) = (v954, v955);
																				break 'b189;
																			}
																		} else {
																			(v1007, v1008) = (v954, v955);
																			break 'b189;
																		}
																	}
																	v1009 = bic_r(v960, v266);
																	v1010 = any(&v1009);
																	if v1010 {
																		v1023 = bsl_r(v1009, add_r(v953, splat(1u32 as u32)), v953);
																		(v952, v953, v954, v955) = (v1009, v1023, v1007, v1008);
																		continue 'l104;
																	} else {
																		(v948, v949) = (v945, v1008);
																		break 'b105;
																	}
																} else {
																	(v948, v949) = (v945, v955);
																	break 'b105;
																}
															} else {
																(v948, v949) = (v945, v955);
																break 'b105;
															}
														}
													} else {
														(v948, v949) = (v865, v866);
														break 'b105;
													}
												}
												v950 = any(&v887);
												if v950 {
													v1027 = bsl_r(v887, add_r(v864, splat(1u32 as u32)), v864);
													(v863, v864, v865, v866) = (v887, v1027, v948, v949);
													continue 'l47;
												} else {
													v869 = v949;
													break 'b62;
												}
											}
										} else {
											v869 = v866;
											break 'b62;
										}
									} else {
										v869 = v866;
										break 'b62;
									}
								}
								v870 = bic_r(v265, v266);
								v871 = any(&v870);
								if v871 {
									(v1032, v1033, v1034, v1035, v1036) = (v870, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
									'l79: loop {
										'b98: {
											v1037 = any(&v1032);
											if v1037 {
												v1044 = clt_r(v1033, splat(v176 as u32));
												v1045 = and_r(v1032, v1044);
												v1046 = any(&v1045);
												if v1046 {
													'b119: {
														v1049 = (words1(v1033)[first(&v1045) & 7] as u32);
														v1050 = ie31207bd53bd36bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1045, v156, v165, v168, v1049, v172, v174);
														if ((v1050 == 4294967295u32)) {
															(v1060, v1061, v1062) = (v1034, v1035, v1036);
															break 'b119;
														} else {
															v1055 = i207ca7650a61b5db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1045, v156, v165, v168, v1049, v172);
															if ((!v1055)) {
																(v1060, v1061, v1062) = (v1034, v1035, v1036);
																break 'b119;
															} else {
																if v1046 {
																	v1067 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																	v1068 = bsl_r(v1045, splat(v1067 as u32), v1034);
																	v1073 = bsl_r(v1045, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1068, v1033), splat(3u32 as u32)))), v1035);
																	v1075 = add64(splat64(v168 as u64), cat_w(v1073, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v1073); stj_u32(v1045, orr_r(splat(1610612736u32 as u32), v1036), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1079 = bsl_r(v1045, add_r(v1036, splat(1u32 as u32)), v1036);
																	(v1060, v1061, v1062) = (v1068, v1073, v1079);
																	break 'b119;
																} else {
																	(v1060, v1061, v1062) = (v1034, v1035, v1036);
																	break 'b119;
																}
															}
														}
													}
													v1063 = bic_r(v1045, v266);
													v1064 = any(&v1063);
													if v1064 {
														v1083 = bsl_r(v1063, add_r(v1033, splat(1u32 as u32)), v1033);
														(v1032, v1033, v1034, v1035, v1036) = (v1063, v1083, v1060, v1061, v1062);
														continue 'l79;
													} else {
														v1039 = v1062;
														break 'b98;
													}
												} else {
													v1039 = v1036;
													break 'b98;
												}
											} else {
												v1039 = v1036;
												break 'b98;
											}
										}
										v1040 = bic_r(v870, v266);
										v1041 = any(&v1040);
										if v1041 {
											(((v250.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1039)[last(&v1040)] as u32));
											(v1090, v1091, v1092, v1093, v1094, v1095) = (v1040, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v869);
											'l122: loop {
												'b146: {
													v1096 = any(&v1090);
													if v1096 {
														v1103 = clt_r(v1091, splat(8u32 as u32));
														v1104 = and_r(v1090, v1103);
														v1105 = any(&v1104);
														if v1105 {
															(v1110, v1111, v1112) = (v1104, splat(0u32 as u32), splat(0u32 as u32));
															'l151: loop {
																'b169: {
																	v1113 = any(&v1110);
																	if v1113 {
																		v1125 = clt_r(v1111, splat(v176 as u32));
																		v1126 = and_r(v1110, v1125);
																		v1127 = any(&v1126);
																		if v1127 {
																			'b190: {
																				v1130 = (words1(v1111)[first(&v1126) & 7] as u32);
																				v1131 = ie31207bd53bd36bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1126, v156, v165, v168, v1130, v172, v174);
																				v1132 = ceq_r(splat(v1131 as u32), v1091);
																				v1133 = v1132;
																				v1134 = and_r(v1126, v1133);
																				v1135 = any(&v1134);
																				if v1135 {
																					v1138 = (words1(v1111)[first(&v1134) & 7] as u32);
																					v1139 = i207ca7650a61b5db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1134, v156, v165, v168, v1138, v172);
																					v1141 = bsl_r(v1134, splat(if ((!v1139)) { u32::MAX } else { 0 }), v1132);
																					v1144 = v1141;
																					break 'b190;
																				} else {
																					v1144 = v1132;
																					break 'b190;
																				}
																			}
																			v1145 = v1144;
																			v1146 = and_r(v1126, v1145);
																			v1148 = bsl_r(v1146, add_r(v1112, splat(1u32 as u32)), v1112);
																			v1149 = bic_r(v1126, v266);
																			v1150 = any(&v1149);
																			if v1150 {
																				v1153 = bsl_r(v1149, add_r(v1111, splat(1u32 as u32)), v1111);
																				(v1110, v1111, v1112) = (v1149, v1153, v1148);
																				continue 'l151;
																			} else {
																				v1115 = v1148;
																				break 'b169;
																			}
																		} else {
																			v1115 = v1112;
																			break 'b169;
																		}
																	} else {
																		v1115 = v1112;
																		break 'b169;
																	}
																}
																'b192: {
																	v1116 = bic_r(v1104, v266);
																	v1118 = ceq_r(v1115, splat(0u32 as u32));
																	v1119 = and_r(v1116, v1118);
																	v1120 = bic_r(v1116, v1119);
																	v1121 = bic_r(v1120, v266);
																	v1122 = any(&v1121);
																	if v1122 {
																		v1156 = add_r(splat(5u32 as u32), v1091);
																		v1160 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v1121, v1156), 4);
																		v1161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1121, v87, v1160);
																		v1162 = (words1(v1115)[first(&v1121) & 7] as u32);
																		v1163 = i64e124c7e43476ee(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1121, v1161, v1162);
																		v1165 = ceq_r(v1163, splat(4294967295u32 as u32));
																		v1166 = and_r(v1121, v1165);
																		v1167 = bic_r(v1121, v1165);
																		v1169 = bsl_r(v1167, v1163, bsl_r(v1166, splat(268435455u32 as u32), v1092));
																		(v1178, v1179, v1180, v1181, v1182, v1183) = (v1121, splat(0u32 as u32), v1093, v1094, v1169, v1095);
																		'l191: loop {
																			v1184 = any(&v1178);
																			if v1184 {
																				v1187 = clt_r(v1179, splat(v176 as u32));
																				v1188 = and_r(v1178, v1187);
																				v1189 = any(&v1188);
																				if v1189 {
																					'b221: {
																						v1192 = (words1(v1179)[first(&v1188) & 7] as u32);
																						v1193 = ie31207bd53bd36bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1188, v156, v165, v168, v1192, v172, v174);
																						v1194 = cne_r(splat(v1193 as u32), v1091);
																						v1195 = v1194;
																						v1196 = bic_r(v1188, v1195);
																						v1197 = any(&v1196);
																						if v1197 {
																							v1200 = (words1(v1179)[first(&v1196) & 7] as u32);
																							v1201 = i207ca7650a61b5db(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1196, v156, v165, v168, v1200, v172);
																							v1202 = bsl_r(v1196, splat(if v1201 { u32::MAX } else { 0 }), v1194);
																							v1205 = v1202;
																							break 'b221;
																						} else {
																							v1205 = v1194;
																							break 'b221;
																						}
																					}
																					'b234: {
																						v1206 = v1205;
																						v1207 = and_r(v1188, v1206);
																						v1208 = bic_r(v1188, v1207);
																						v1209 = bic_r(v1208, v266);
																						v1210 = any(&v1209);
																						if v1210 {
																							v1213 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							v1214 = bsl_r(v1209, splat(v1213 as u32), v1180);
																							v1219 = bsl_r(v1209, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1214, v1179), splat(3u32 as u32)))), v1181);
																							v1221 = add64(splat64(v168 as u64), cat_w(v1219, R([vdupq_n_u32(0); 1])));
																							{ let i = words1(v1219); stj_u32(v1209, orr_r(splat(1610612736u32 as u32), v1182), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v1225 = cne_r(v1182, splat(268435455u32 as u32));
																							v1226 = and_r(v1209, v1225);
																							v1228 = bsl_r(v1226, add_r(v1182, splat(1u32 as u32)), v1182);
																							v1230 = bsl_w(v1226, add64(v1183, splat64(1u64 as u64)), v1183);
																							(v1233, v1234, v1235, v1236) = (v1214, v1219, v1228, v1230);
																							break 'b234;
																						} else {
																							(v1233, v1234, v1235, v1236) = (v1180, v1181, v1182, v1183);
																							break 'b234;
																						}
																					}
																					v1237 = bic_r(v1188, v266);
																					v1238 = any(&v1237);
																					if v1238 {
																						v1241 = bsl_r(v1237, add_r(v1179, splat(1u32 as u32)), v1179);
																						(v1178, v1179, v1180, v1181, v1182, v1183) = (v1237, v1241, v1233, v1234, v1235, v1236);
																						continue 'l191;
																					} else {
																						(v1172, v1173, v1174, v1175) = (v1169, v1233, v1234, v1236);
																						break 'b192;
																					}
																				} else {
																					(v1172, v1173, v1174, v1175) = (v1169, v1180, v1181, v1183);
																					break 'b192;
																				}
																			} else {
																				(v1172, v1173, v1174, v1175) = (v1169, v1180, v1181, v1183);
																				break 'b192;
																			}
																		}
																	} else {
																		(v1172, v1173, v1174, v1175) = (v1092, v1093, v1094, v1095);
																		break 'b192;
																	}
																}
																v1176 = any(&v1116);
																if v1176 {
																	v1245 = bsl_r(v1116, add_r(v1091, splat(1u32 as u32)), v1091);
																	(v1090, v1091, v1092, v1093, v1094, v1095) = (v1116, v1245, v1172, v1173, v1174, v1175);
																	continue 'l122;
																} else {
																	v1098 = v1175;
																	break 'b146;
																}
															}
														} else {
															v1098 = v1095;
															break 'b146;
														}
													} else {
														v1098 = v1095;
														break 'b146;
													}
												}
												v1099 = bic_r(v1040, v266);
												v1100 = any(&v1099);
												if v1100 {
													v1248 = v250.wrapping_add(344u64);
													v1249 = (((v1248 as u64)) as *const u64).read_unaligned();
													(((v1248 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1249 as u64), v1098))[last(&v1099)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_change_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i664321c2a714f0e9(cx: Cx) {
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
	ie200ec84d7ca941a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

