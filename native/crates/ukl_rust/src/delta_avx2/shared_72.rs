//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0cf987487a1d0a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i80e9130c43e0a0ec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib14774648ed04c32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v14 as u32));
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v19 = (l64(v15)[first(&v1)] as u64);
		v21 = eq64(v15, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v26 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v19, v17);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v34 = (((v13 as u64)) as *const u32).read_unaligned();
	v35 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v34 as u32));
	v36 = fla(cx.fp as u64 + 20748, 64);
	v37 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return v37;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib168fe57d25ee576(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v12, a1, a2, true);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v67 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v3);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v3)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v3, v76);
				v78 = (l64(v23)[first(&v3)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v3, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
					break 'b12;
				} else {
					i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v3);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v3, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v103 = fla(cx.fp as u64 + 25176, 104);
			v104 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v106 = bsl_r(v100, mul_r(v102, v104), splat(0u32 as u32));
			v29 = v106;
			break 'b5;
		} else {
			v27 = i991d6824d95f2a17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1aff434a697d2d8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v48: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 1536, 40);
			v22 = fla(cx.fp as u64 + 8448, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a0), &v1, 24);
			v24 = fla(cx.fp as u64 + 8472, 40);
			v26 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v28 = fla(cx.fp as u64 + 8476, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v30 = fla(cx.fp as u64 + 8480, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v32 = fla(cx.fp as u64 + 8484, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v34 = fla(cx.fp as u64 + 9728, 40);
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v36 = fla(cx.fp as u64 + 2816, 40);
			cpy(at((cx.fp as u64 + 2816), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 1536), iota(0), 40), at((cx.fp as u64 + 2816), iota(0), 40), &v1, 40);
			v39 = fla(cx.fp as u64 + 4096, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a1), &v1, 24);
			v42 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v42, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v48 = fla(cx.fp as u64 + 5376, 40);
			cpy(at((cx.fp as u64 + 5376), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 4096), iota(0), 40), at((cx.fp as u64 + 5376), iota(0), 40), &v1, 40);
			(v56, v57, v58) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				v59 = id99cc782c89eac80(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v21);
				v60 = id99cc782c89eac80(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v39);
				v62 = cne_r(v59, v60);
				v63 = and_r(v56, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v57);
				v65 = orr_r(v58, v63);
				v66 = bic_r(v56, v65);
				v68 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v59.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v69 = and_r(v66, v68);
				v71 = bsl_r(v69, ceq_r(v59, splat((-1i64 as i32) as u32)), v64);
				v72 = orr_r(v65, v69);
				v73 = bic_r(v56, v72);
				v74 = any(&v73);
				if v74 {
					(v56, v57, v58) = (v73, v71, v72);
					continue 'l3;
				} else {
					v54 = v71;
					break 'b4;
				}
			}
		} else {
			v52 = i91049b4cb8582c67(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14);
			v54 = v52;
			break 'b4;
		}
	}
	return v54;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1ce4b878427339a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = id90f10d790b65bb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		ia805007b72a79096(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1d646bacff44359(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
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
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	'b5: {
		v1 = k;
		v18 = 0u32;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v58 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v66 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v65, splat(a11 as u32));
				v67 = ia0869937e60829e7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v68 = ceq_r(v67, a9);
				v69 = v68;
				v70 = and_r(v1, v69);
				v71 = any(&v70);
				if v71 {
					v80 = lda_u32(add64(a1, cat_w(add_r(v66, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v84 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v86 = bsl_r(v70, ceq_r(v80, v84), v68);
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v86);
					break 'b6;
				} else {
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v68);
					break 'b6;
				}
			}
			'l6: loop {
				v93 = any(&v89);
				if v93 {
					v98 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
					v99 = bsl_r(v89, v98, v91);
					v102 = and_r(clt_r(v90, v99), v92);
					v103 = and_r(v89, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (words1(v90)[first(&v103)] as u32);
						v108 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a7, a8, v107);
						v109 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a10, v66, v107);
						v111 = bsl_r(v103, eq64(v108, v109), v92);
						if v104 {
							v115 = bsl_r(v103, add_r(v90, splat(1u32 as u32)), v90);
							(v89, v90, v91, v92) = (v103, v115, v99, v111);
							continue 'l6;
						} else {
							v75 = v111;
							break 'b5;
						}
					} else {
						v75 = v92;
						break 'b5;
					}
				} else {
					v75 = v92;
					break 'b5;
				}
			}
		} else {
			v73 = ifdac05066a6b9dbf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9, a10, a11, a12);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib20f3f7631bf609e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2540d86c6dee009(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v30: i64;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v96: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v213: R<2>;
	let mut v217: u64;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v234: R<2>;
	let mut v238: u64;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v263: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v266: R<1>;
	v4 = k;
	v15 = 0u32;
	v30 = 0i64;
	v34 = (l64(a0)[first(&v4)] as u64);
	v36 = eq64(a0, splat64(v34 as u64));
	v37 = bic_r(v4, v36);
	v38 = (l64(a1)[first(&v4)] as u64);
	v40 = eq64(a1, splat64(v38 as u64));
	v41 = bic_r(v4, v40);
	v42 = orr_r(v37, v41);
	v43 = any(&v42);
	if v43 {
		v46 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
		v47 = fla(cx.fp as u64 + 12800, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = fla(cx.fp as u64 + 12808, 88);
		v50 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v50 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 12816, 88);
		v53 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v53, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v55 = add64(v47, splat64(40u64 as u64));
		v56 = (cx.fp as u64 + 20992);
		(((v56 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v59 = (cx.fp as u64 + 21000);
		(((v59 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v61 = (cx.fp as u64 + 21504);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v63 = (cx.fp as u64 + 15616);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v63 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v63 as u64); 8], &v4, 16);
		v66 = add64(v47, splat64(56u64 as u64));
		(((v56 as u64)) as *mut u64).write_unaligned(0u64);
		(((v59 as u64)) as *mut i64).write_unaligned(v50);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v70 = (cx.fp as u64 + 16128);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v70 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v70 as u64); 8], &v4, 16);
		v73 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 12884, 88);
		v78 = add64(a1, splat64(20u64 as u64));
		v79 = lda_u32(v78, v4);
		{ let i = words1(iota(0)); stj_u32(v4, v79, |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v4, splat(0u32 as u32), splat(v15 as u32), splat(v15 as u32), splat64(v30 as u64), splat64(v30 as u64), splat64(v30 as u64), splat(v15 as u32), splat(v15 as u32), splat(if false { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v94 = any(&v84);
				if v94 {
					v104 = mul_r(v85, splat(128u32 as u32));
					v105 = lda_u32(v78, v84);
					v107 = clt_r(v104, v105);
					v108 = and_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b13: {
							v113 = lda_u32(add64(a1, splat64(24u64 as u64)), v108);
							v115 = lda_u32(add64(a1, splat64(28u64 as u64)), v108);
							v117 = add_r(v113, mul_r(v85, v115));
							v118 = lda_u32(v78, v108);
							v119 = sub_r(v118, v104);
							v121 = clt_r(splat(128u32 as u32), v119);
							v122 = and_r(v108, v121);
							v123 = bic_r(v108, v121);
							v125 = bsl_r(v123, v119, bsl_r(v122, splat(128u32 as u32), v86));
							v126 = bsl_r(v108, v125, v87);
							v129 = lda_u64(add64(v46, cat_w(v117, R([vdupq_n_u32(0); 1]))), v108);
							v133 = lda_u64(add64(v46, cat_w(add_r(v117, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							v134 = fla(cx.fp as u64 + 18176, 16);
							v138 = lda_u64(add64(v46, cat_w(add_r(v117, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v138, |j| (((cx.fp as u64 + 18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v140 = fla(cx.fp as u64 + 18184, 16);
							v144 = lda_u64(add64(v46, cat_w(add_r(v117, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v144, |j| (((cx.fp as u64 + 18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v146 = fla(cx.fp as u64 + 18688, 16);
							v150 = lda_u64(add64(v46, cat_w(add_r(v117, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v150, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 18696, 16);
							v156 = lda_u64(add64(v46, cat_w(add_r(v117, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							{ let i = words1(iota(0)); stj_u64(v108, v156, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v161 = lda_u32(add64(v46, cat_w(add_r(v117, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
							v164 = add64(v46, cat_w(add_r(v117, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
							v165 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
							sta_u64(v164, v108, v165);
							v169 = add64(v46, cat_w(add_r(v117, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
							v170 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
							sta_u32(v169, v108, v170);
							v172 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v174 = lt64s(v129, v172);
							v175 = and_r(v108, v174);
							v176 = bic_r(v108, v174);
							v177 = bsl_w(v175, v129, v88);
							v178 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v179 = bsl_w(v176, v178, v177);
							{ let i = words1(iota(0)); stj_u64(v108, v179, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v181 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v183 = lt64s(v181, v133);
							v184 = and_r(v108, v183);
							v185 = bic_r(v108, v183);
							v186 = bsl_w(v184, v133, v89);
							v187 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v188 = bsl_w(v185, v187, v186);
							{ let i = words1(iota(0)); stj_u64(v108, v188, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v190 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v192 = lt64s(v190, v129);
							v193 = and_r(v108, v192);
							v194 = bic_r(v108, v192);
							v195 = bsl_w(v193, v129, v90);
							v196 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v197 = bsl_w(v194, v196, v195);
							{ let i = words1(iota(0)); stj_u64(v108, v197, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v199 = fla(cx.fp as u64 + 19456, 16);
							v200 = (l64(v55)[first(&v108)] as u64);
							v202 = eq64(v55, splat64(v200 as u64));
							v203 = bic_r(v108, v202);
							v204 = (l64(v134)[first(&v108)] as u64);
							v206 = eq64(v134, splat64(v204 as u64));
							v207 = bic_r(v108, v206);
							v208 = orr_r(v203, v207);
							v209 = any(&v208);
							if v209 {
								ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v55, v134);
								v213 = fla(cx.fp as u64 + 22528, 16);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v108, 16);
								break 'b13;
							} else {
								i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v200, v204);
								v217 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), [(v217 as u64); 8], &v108, 16);
								break 'b13;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19456), iota(0), 16), &v108, 16);
							v221 = fla(cx.fp as u64 + 19968, 16);
							v222 = (l64(v66)[first(&v108)] as u64);
							v224 = eq64(v66, splat64(v222 as u64));
							v225 = bic_r(v108, v224);
							v226 = (l64(v146)[first(&v108)] as u64);
							v228 = eq64(v146, splat64(v226 as u64));
							v229 = bic_r(v108, v228);
							v230 = orr_r(v225, v229);
							v231 = any(&v230);
							if v231 {
								i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v66, v146);
								v234 = fla(cx.fp as u64 + 22528, 16);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v108, 16);
								break 'b19;
							} else {
								i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v222, v226);
								v238 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v238 as u64); 8], &v108, 16);
								break 'b19;
							}
						}
						cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 19968), iota(0), 16), &v108, 16);
						v242 = and_r(v161, splat(65535u32 as u32));
						v243 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u32(v108, add_r(v243, v242), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v246 = cat_w(v126, R([vdupq_n_u32(0); 1]));
						v247 = v133;
						v249 = sub64(v247, v129);
						v250 = { let w0 = l64(v249); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
						v252 = bsl_r(v108, (lo::<1, 2>(v250)), v91);
						v254 = bsl_r(v108, sub_r(splat(64u32 as u32), v252), v92);
						v256 = mul64(v246, cat_w(v254, R([vdupq_n_u32(0); 1])));
						v257 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u64(v108, add64(v257, v256), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v263 = bsl_r(v108, orr_r(v93, cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v93);
						if v109 {
							v266 = bsl_r(v108, add_r(v85, splat(1u32 as u32)), v85);
							(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v108, v266, v125, v126, v179, v188, v197, v252, v254, v263);
							continue 'l3;
						} else {
							v96 = v263;
							break 'b8;
						}
					} else {
						v96 = v93;
						break 'b8;
					}
				} else {
					v96 = v93;
					break 'b8;
				}
			}
			'b14: {
				v97 = fla(cx.fp as u64 + 12824, 88);
				v98 = lda_u32(v78, v4);
				v100 = ceq_r(v98, splat(0u32 as u32));
				v101 = bic_r(v4, v100);
				v102 = any(&v101);
				if v102 {
					v269 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v101, a0, a1, splat(0u32 as u32));
					v270 = bsl_w(v101, v269, splat64((0i64 as i64) as u64));
					v273 = v270;
					break 'b14;
				} else {
					v273 = splat64((0i64 as i64) as u64);
					break 'b14;
				}
			}
			'b20: {
				{ let i = words1(iota(0)); stj_u64(v4, v273, |j| (((cx.fp as u64 + 12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
				v275 = fla(cx.fp as u64 + 12832, 88);
				v276 = lda_u32(v78, v4);
				v278 = ceq_r(v276, splat(0u32 as u32));
				v279 = bic_r(v4, v278);
				v280 = any(&v279);
				if v280 {
					v282 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
					v283 = lda_u32(v78, v279);
					v285 = iacef3bb303496c64(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, a0, a1, sub_r(v283, splat(1u32 as u32)));
					v286 = lda_u32(v78, v279);
					v287 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, v282, v285, v286);
					v288 = bsl_w(v279, v287, splat64((0i64 as i64) as u64));
					v291 = v288;
					break 'b20;
				} else {
					v291 = splat64((0i64 as i64) as u64);
					break 'b20;
				}
			}
			{ let i = words1(iota(0)); stj_u64(v4, v291, |j| (((cx.fp as u64 + 12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v294 = add64(v46, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v295 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
			sta_u64(v294, v4, v295);
			v299 = add64(v46, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v300 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
			sta_u64(v299, v4, v300);
			v304 = add64(v46, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v305 = fla(cx.fp as u64 + 12840, 88);
			v306 = ld_u64(((cx.fp as u64 + 12840)) as *const u8, iota(0), 88);
			sta_u64(v304, v4, v306);
			v310 = add64(v46, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v311 = fla(cx.fp as u64 + 12848, 88);
			v312 = ld_u64(((cx.fp as u64 + 12848)) as *const u8, iota(0), 88);
			sta_u64(v310, v4, v312);
			v316 = add64(v46, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v317 = fla(cx.fp as u64 + 12856, 88);
			v318 = ld_u64(((cx.fp as u64 + 12856)) as *const u8, iota(0), 88);
			sta_u64(v316, v4, v318);
			v322 = add64(v46, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v323 = fla(cx.fp as u64 + 12864, 88);
			v324 = ld_u64(((cx.fp as u64 + 12864)) as *const u8, iota(0), 88);
			sta_u64(v322, v4, v324);
			v328 = add64(v46, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
			v329 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
			sta_u64(v328, v4, v329);
			v333 = add64(v46, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			v334 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
			sta_u32(v333, v4, v334);
			v338 = add64(v46, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
			v339 = ld_u32(((cx.fp as u64 + 12884)) as *const u8, iota(0), 88);
			sta_u32(v338, v4, v339);
			v343 = add64(v46, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
			v344 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
			sta_u64(v343, v4, v344);
			v348 = add64(v46, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
			v349 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
			sta_u64(v348, v4, v349);
			v353 = add64(v46, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
			v354 = ld_u64(((cx.fp as u64 + 12832)) as *const u8, iota(0), 88);
			sta_u64(v353, v4, v354);
			v358 = add64(v46, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
			v359 = v96;
			v360 = bic_r(v4, v359);
			sta_u32(v358, v4, bsl_r(v360, splat(0u32 as u32), splat(1u32 as u32)));
			return ;
		}
	} else {
		i53e8228aa2e34236(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v34, v38, a2);
		return ;
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib26a3229492a60da(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v135: u64;
	let mut v139: u32;
	let mut v140: R<2>;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 44032);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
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
			v114 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 1]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				'b15: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v125 = splat(if ((v68 == v68)) { u32::MAX } else { 0 });
					v126 = bic_r(v119, v125);
					v127 = any(&v126);
					if v127 {
						iba16eebb84aad2bc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, splat64(v51 as u64), splat64(v68 as u64));
						v131 = fla(cx.fp as u64 + 41472, 208);
						cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 41472), iota(0), 208), &v119, 208);
						break 'b15;
					} else {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
						v135 = (cx.fp as u64 + 41472);
						cpy(at((cx.fp as u64 + 19968), iota(0), 208), [(v135 as u64); 8], &v119, 208);
						break 'b15;
					}
				}
				v139 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, splat(v139 as u32));
				ie884f40459b70865(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, v140, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib278d1a79d70859e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v18: i64;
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
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: u64;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	'b5: {
		v1 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v18 = 0i64;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a6, splat64(324u64 as u64));
				v58 = lda_u32(v57, v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v66 = i5d834b8bb1a14319(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v1, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v76 = fla(cx.fp as u64 + 37376, 256);
					cpy(at((cx.fp as u64 + 37376), iota(0), 256), l64(a0), &v69, 176);
					v78 = fla(cx.fp as u64 + 37552, 256);
					{ let i = words1(iota(0)); stj_u64(v69, a1, |j| (((cx.fp as u64 + 37552)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v80 = fla(cx.fp as u64 + 37560, 256);
					{ let i = words1(iota(0)); stj_u64(v69, a4, |j| (((cx.fp as u64 + 37560)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v82 = fla(cx.fp as u64 + 37568, 256);
					{ let i = words1(iota(0)); stj_u64(v69, a6, |j| (((cx.fp as u64 + 37568)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v84 = fla(cx.fp as u64 + 37576, 256);
					{ let i = words1(iota(0)); stj_u32(v69, a7, |j| (((cx.fp as u64 + 37576)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64 + 37376).wrapping_add(208u64), iota(0), 256), l64(a5), &v69, 48);
					v88 = fla(cx.fp as u64 + 45568, 256);
					cpy(at((cx.fp as u64 + 45568), iota(0), 256), at((cx.fp as u64 + 37376), iota(0), 256), &v69, 256);
					v90 = fla(cx.fp as u64 + 9216, 256);
					cpy(at((cx.fp as u64 + 9216), iota(0), 256), at((cx.fp as u64 + 45568), iota(0), 256), &v69, 256);
					v96 = ia2646ed4b60e25e8(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v69, v90, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
					(v99, v100) = (v69, v96);
					break 'b6;
				} else {
					(v99, v100) = (v12, splat64(v18 as u64));
					break 'b6;
				}
			}
			v101 = bic_r(v1, v99);
			v102 = any(&v101);
			if v102 {
				'b11: {
					v104 = lda_u32(v57, v101);
					v111 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v101);
					v112 = fla(cx.fp as u64 + 17664, 168);
					v113 = fla(cx.fp as u64 + 23040, 168);
					v114 = (l64(a0)[first(&v101)] as u64);
					v116 = eq64(a0, splat64(v114 as u64));
					v117 = bic_r(v101, v116);
					v118 = (l64(a2)[first(&v101)] as u64);
					v120 = eq64(a2, splat64(v118 as u64));
					v121 = bic_r(v101, v120);
					v122 = orr_r(v117, v121);
					v123 = (l64(a3)[first(&v101)] as u64);
					v125 = eq64(a3, splat64(v123 as u64));
					v126 = bic_r(v101, v125);
					v127 = orr_r(v122, v126);
					v128 = any(&v127);
					if v128 {
						i9fe08c6906965ee8(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, a0, a2, v111, a3);
						v132 = fla(cx.fp as u64 + 40960, 168);
						cpy(at((cx.fp as u64 + 23040), iota(0), 168), at((cx.fp as u64 + 40960), iota(0), 168), &v101, 168);
						break 'b11;
					} else {
						i688060cd7323871a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, v114, v118, v111, v123);
						v136 = fla(cx.fp as u64 + 40960, 168);
						cpy(at((cx.fp as u64 + 23040), iota(0), 168), at((cx.fp as u64 + 40960), iota(0), 168), &v101, 168);
						break 'b11;
					}
				}
				cpy(at((cx.fp as u64 + 17664), iota(0), 168), at((cx.fp as u64 + 23040), iota(0), 168), &v101, 168);
				v146 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v111), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v101);
				v147 = v146;
				v152 = i0ff94832e40a6a22(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, a1, v112, v147, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
				v153 = bsl_w(v101, v152, v100);
				v74 = v153;
				break 'b5;
			} else {
				v74 = v100;
				break 'b5;
			}
		} else {
			v72 = ied711c9debfcbe88(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2aa69f42a49b647(cx: Cx) {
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
	i0e44a060b86e448f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_held_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2cba673ad9fc52b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v91: R<1>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	'b5: {
		v2 = k;
		v18 = add_r(a8, splat(8u32 as u32));
		v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = ceq_r(a9, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 9472, 352);
				v29 = fla(cx.fp as u64 + 20736, 352);
				icfc16f0299d08995(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v25, a0, a9);
				v31 = fla(cx.fp as u64 + 50688, 352);
				cpy(at((cx.fp as u64 + 20736), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v25, 352);
				cpy(at((cx.fp as u64 + 9472), iota(0), 352), at((cx.fp as u64 + 20736), iota(0), 352), &v25, 352);
				v34 = fla(cx.fp as u64 + 9772, 352);
				v36 = clt_r(v21, splat(2u32 as u32));
				v37 = bic_r(v25, v36);
				{ let i = words1(iota(0)); stj_u32(v25, bsl_r(v37, splat(2u32 as u32), v21), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v40 = fla(cx.fp as u64 + 9752, 352);
				{ let i = words1(iota(0)); stj_u64(v25, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v43 = cgt_r(v21, splat(0u32 as u32));
				v44 = and_r(v25, v43);
				v45 = any(&v44);
				if v45 {
					v50 = fla(cx.fp as u64 + 9736, 352);
					v51 = ied711c9debfcbe88(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
					{ let i = words1(iota(0)); stj_u64(v44, v51, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v56 = cgt_r(v21, splat(1u32 as u32));
				v57 = and_r(v25, v56);
				v58 = any(&v57);
				if v58 {
					v60 = fla(cx.fp as u64 + 9744, 352);
					v61 = ied711c9debfcbe88(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v57, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
					{ let i = words1(iota(0)); stj_u64(v57, v61, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v65 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v25, v28);
			(v67, v68, v69, v70) = (v25, v65, v24, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v71 = any(&v67);
					if v71 {
						v79 = cne_r(v68, splat(4294967295u32 as u32));
						v80 = and_r(v67, v79);
						v81 = any(&v80);
						if v81 {
							(v86, v87, v88) = (v80, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l16: loop {
								'b21: {
									v89 = any(&v86);
									if v89 {
										v102 = and_r(clt_r(v87, v21), v88);
										v103 = and_r(v86, v102);
										v104 = any(&v103);
										if v104 {
											v107 = ib30af4d3981d3da9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, a0, a9, v68, v87);
											v108 = (words1(v87)[first(&v103)] as u32);
											v109 = ib278d1a79d70859e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v108);
											v111 = bsl_r(v103, eq64(v107, v109), v88);
											v112 = bic_r(v103, v69);
											v113 = any(&v112);
											if v113 {
												v117 = bsl_r(v112, add_r(v87, splat(1u32 as u32)), v87);
												(v86, v87, v88) = (v112, v117, v111);
												continue 'l16;
											} else {
												v91 = v111;
												break 'b21;
											}
										} else {
											v91 = v88;
											break 'b21;
										}
									} else {
										v91 = v88;
										break 'b21;
									}
								}
								v92 = bic_r(v80, v69);
								v93 = v91;
								v94 = and_r(v92, v93);
								v95 = bsl_r(v94, v68, v70);
								v96 = orr_r(v69, v94);
								v97 = bic_r(v80, v96);
								v98 = any(&v97);
								if v98 {
									v120 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v97, v28);
									v121 = bsl_r(v97, v120, v68);
									(v67, v68, v69, v70) = (v97, v121, v96, v95);
									continue 'l10;
								} else {
									(v73, v74) = (v96, v95);
									break 'b15;
								}
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b15;
						}
					} else {
						(v73, v74) = (v69, v70);
						break 'b15;
					}
				}
				v75 = bic_r(v25, v73);
				v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
				v48 = v76;
				break 'b5;
			}
		} else {
			v48 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib30af4d3981d3da9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i63603a72d6505629(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i6c52d004f45be985(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib30b85a766872a79(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = id8c57046b8342075(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib34a365ca636d7f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		i985c42ab414fc235(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib34edb8fa4833f24(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v20: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v86: bool;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v88: R<1>;
	let mut v68: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v219: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v225: R<1>;
	let mut v227: u64;
	let mut v228: R<1>;
	let mut v252: R<1>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v20 = 0i64;
		v21 = (l64(a0)[first(&v3)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b7: {
				if ((0u32 < a1)) {
					v33 = 0u32;
					'l6: loop {
						'b11: {
							v34 = fla(cx.fp as u64 + 18944, 8);
							v35 = (v33 as u64);
							v37 = add64(a0, splat64(v35.wrapping_mul(80u64) as u64));
							v38 = fla(cx.fp as u64 + 19200, 8);
							v39 = (l64(v37)[first(&v3)] as u64);
							v41 = eq64(v37, splat64(v39 as u64));
							v42 = bic_r(v3, v41);
							v43 = any(&v42);
							if v43 {
								i9c981028a1d1d2e3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v37, a2);
								v48 = fla(cx.fp as u64 + 23552, 8);
								cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
								break 'b11;
							} else {
								i07b48929b8c03fec(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v39, a2);
								v52 = fla(cx.fp as u64 + 23552, 8);
								cpy(at((cx.fp as u64 + 19200), iota(0), 8), at((cx.fp as u64 + 23552), iota(0), 8), &v3, 8);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 18944), iota(0), 8), at((cx.fp as u64 + 19200), iota(0), 8), &v3, 8);
						v56 = fla(cx.fp as u64 + 1536, 260);
						v57 = v35.wrapping_mul(4u64);
						v58 = add64(v56, splat64(v57 as u64));
						v59 = ld_u32(((cx.fp as u64 + 18944)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v59, |j| (((cx.fp as u64 + 1536).wrapping_add((v57 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v61 = fla(cx.fp as u64 + 9984, 260);
						v62 = add64(v61, splat64(v57 as u64));
						v63 = fla(cx.fp as u64 + 18948, 8);
						v64 = ld_u32(((cx.fp as u64 + 18948)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v64, |j| (((cx.fp as u64 + 9984).wrapping_add((v57 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v66 = any(&v3);
						if v66 {
							v68 = v33.wrapping_add(1u32);
							if v66 {
								if ((v68 < a1)) {
									v33 = v68;
									continue 'l6;
								} else {
									(v76, v77, v78, v79, v80, v81) = (v3, v10, splat(0u32 as u32), splat(v12 as u32), splat64(v20 as u64), splat64(v20 as u64));
									break 'b7;
								}
							} else {
								(v76, v77, v78, v79, v80, v81) = (v3, v10, splat(0u32 as u32), splat(v12 as u32), splat64(v20 as u64), splat64(v20 as u64));
								break 'b7;
							}
						} else {
							(v76, v77, v78, v79, v80, v81) = (v3, v10, splat(0u32 as u32), splat(v12 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b7;
						}
					}
				} else {
					(v76, v77, v78, v79, v80, v81) = (v3, v10, splat(0u32 as u32), splat(v12 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b7;
				}
			}
			'l7: loop {
				(v83, v84, v85) = (v76, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l10: loop {
					'b18: {
						v86 = any(&v83);
						if v86 {
							v99 = clt_r(v84, splat(a1 as u32));
							v100 = and_r(v83, v99);
							v101 = any(&v100);
							if v101 {
								'b29: {
									v104 = fla(cx.fp as u64 + 1536, 260);
									v105 = cat_w(v84, R([vdupq_n_u32(0); 1]));
									v106 = mul64(v105, splat64(4u64 as u64));
									v107 = add64(v104, v106);
									v108 = lda_u32(v107, v100);
									v109 = fla(cx.fp as u64 + 9984, 260);
									v111 = lda_u32(add64(v109, v106), v100);
									v112 = clt_r(v108, v111);
									v113 = v112;
									v114 = and_r(v100, v113);
									v115 = any(&v114);
									if v115 {
										'b33: {
											v118 = ceq_r(v85, splat(4294967295u32 as u32));
											v119 = v118;
											v120 = bic_r(v114, v119);
											v121 = any(&v120);
											if v121 {
												v132 = add64(a0, mul64(v105, splat64(80u64 as u64)));
												v133 = lda_u32(v107, v120);
												v134 = cat_w(v85, R([vdupq_n_u32(0); 1]));
												v136 = add64(a0, mul64(v134, splat64(80u64 as u64)));
												v139 = lda_u32(add64(v104, mul64(v134, splat64(4u64 as u64))), v120);
												v140 = i4ef4e76fe27f2430(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v120, v132, v133, v136, v139);
												v141 = bsl_r(v120, v140, v118);
												v144 = v141;
												break 'b33;
											} else {
												v144 = v118;
												break 'b33;
											}
										}
										v145 = bsl_r(v114, v144, v112);
										v124 = v145;
										break 'b29;
									} else {
										v124 = v112;
										break 'b29;
									}
								}
								v125 = v124;
								v126 = and_r(v100, v125);
								v127 = bsl_r(v126, v84, v85);
								v128 = bic_r(v100, v77);
								v129 = any(&v128);
								if v129 {
									v148 = bsl_r(v128, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84, v85) = (v128, v148, v127);
									continue 'l10;
								} else {
									v88 = v127;
									break 'b18;
								}
							} else {
								v88 = v85;
								break 'b18;
							}
						} else {
							v88 = v85;
							break 'b18;
						}
					}
					'b32: {
						v89 = bic_r(v76, v77);
						v91 = ceq_r(v88, splat(4294967295u32 as u32));
						v92 = and_r(v89, v91);
						v93 = bsl_r(v92, v78, v79);
						v94 = orr_r(v77, v92);
						v95 = bic_r(v89, v94);
						v96 = any(&v95);
						if v96 {
							'b38: {
								v151 = fla(cx.fp as u64 + 1536, 260);
								v152 = cat_w(v88, R([vdupq_n_u32(0); 1]));
								v154 = add64(v151, mul64(v152, splat64(4u64 as u64)));
								v155 = lda_u32(v154, v95);
								sta_u32(v154, v95, add_r(v155, splat(1u32 as u32)));
								v159 = add64(a0, mul64(v152, splat64(80u64 as u64)));
								v161 = cne_r(lda_u8(add64(v159, splat64(64u64 as u64)), v95), R([vdupq_n_u32(0); 1]));
								v162 = v161;
								v163 = and_r(v95, v162);
								v164 = any(&v163);
								if v164 {
									'b41: {
										v173 = fla(cx.fp as u64 + 19968, 80);
										cpy(at((cx.fp as u64 + 19968), iota(0), 80), l64(v159), &v163, 80);
										v175 = fla(cx.fp as u64 + 20028, 80);
										v176 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
										v178 = ceq_r(v176, splat(4294967295u32 as u32));
										v179 = and_r(v163, v178);
										v180 = bic_r(v163, v178);
										v181 = bsl_w(v179, splat64((0i64 as i64) as u64), v80);
										v182 = any(&v180);
										if v182 {
											v194 = ld_u32(((cx.fp as u64 + 20028)) as *const u8, iota(0), 80);
											v195 = i6c52d004f45be985(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v180, v173, v155, v194);
											v196 = bsl_w(v180, v195, v181);
											v199 = v196;
											break 'b41;
										} else {
											v199 = v181;
											break 'b41;
										}
									}
									v200 = bsl_w(v163, v199, v81);
									v202 = bsl_r(v163, ne64(v200, a2), v161);
									(v185, v186, v187) = (v202, v199, v200);
									break 'b38;
								} else {
									(v185, v186, v187) = (v161, v80, v81);
									break 'b38;
								}
							}
							v188 = v185;
							v189 = and_r(v95, v188);
							v190 = bic_r(v95, v189);
							v191 = bic_r(v190, v94);
							v192 = any(&v191);
							if v192 {
								v204 = i712f3fad688f2137(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v191, a0, v88, a2, v155);
								v205 = v204;
								v206 = and_r(v191, v205);
								v207 = orr_r(v189, v206);
								v208 = bic_r(v191, v207);
								v209 = bic_r(v208, v94);
								v210 = any(&v209);
								if v210 {
									'b49: {
										if ((a3 != 0u64)) {
											(v221, v222) = (v209, splat(0u32 as u32));
											'l48: loop {
												'b54: {
													v223 = any(&v221);
													if v223 {
														v237 = lda_u32(add64(v159, splat64(56u64 as u64)), v221);
														v239 = clt_r(v222, v237);
														v240 = and_r(v221, v239);
														v241 = any(&v240);
														if v241 {
															v244 = add_r(a4, v78);
															v245 = i6c52d004f45be985(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v240, v159, v155, v222);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v240, splat64(a3 as u64), v244, v222, v245);
															v247 = bic_r(v240, v94);
															v248 = any(&v247);
															if v248 {
																v252 = bsl_r(v247, add_r(v222, splat(1u32 as u32)), v222);
																(v221, v222) = (v247, v252);
																continue 'l48;
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													} else {
														break 'b54;
													}
												}
												v225 = add_r(a4, v78);
												v227 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
												v228 = mul_r(splat(4u32 as u32), v225);
												{ let i = words1(v228); stj_u32(v209, splat(a5 as u32), |j| ((0u64.wrapping_add((v227 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v209, splat64(a3 as u64), v225, splat(a5 as u32));
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									v219 = bsl_r(v209, add_r(v78, splat(1u32 as u32)), v78);
									(v167, v168, v169) = (v219, v186, v187);
									break 'b32;
								} else {
									(v167, v168, v169) = (v78, v186, v187);
									break 'b32;
								}
							} else {
								(v167, v168, v169) = (v78, v186, v187);
								break 'b32;
							}
						} else {
							(v167, v168, v169) = (v78, v80, v81);
							break 'b32;
						}
					}
					v170 = bic_r(v76, v94);
					v171 = any(&v170);
					if v171 {
						(v76, v77, v78, v79, v80, v81) = (v170, v94, v167, v93, v168, v169);
						continue 'l7;
					} else {
						v31 = v93;
						break 'b5;
					}
				}
			}
		} else {
			v29 = i3c66577117a12e93(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `by_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib36e24d483321627(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v21: R<1>;
	let mut v52: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v10 as u64) as *mut u8, 104); }
	(v13, v14, v15, v16) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = (cx.fp as u64 + 96);
				v26 = (((v25 as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v14, splat(v26 as u32));
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = v10.wrapping_add(80u64);
					v36 = add64(splat64(v33 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v37 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v38 = i87af37380a9045b8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v29, v14), 4);
					v40 = i87af37380a9045b8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v52 = bsl_r(v47, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v47, v52, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `k0_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib398c505c9a43621(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 1]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3dcf4b7b6410682(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v43: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v2)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = (l64(a2)[first(&v2)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			(v36, v37, v38, v39, v40, v41, v42) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v19 { u32::MAX } else { 0 }), v7, splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v43 = any(&v36);
					if v43 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v36);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
						v56 = bsl_r(v36, v55, v38);
						v58 = clt_r(v37, v56);
						v59 = and_r(v36, v58);
						v60 = any(&v59);
						if v60 {
							'b12: {
								v67 = bsl_r(v59, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v37)))), v39);
								v68 = lda_u64(v50, v59);
								v69 = cat_w(v67, R([vdupq_n_u32(0); 1]));
								v71 = lda_u32(add64(v68, v69), v59);
								v73 = ceq_r(v71, splat(3u32 as u32));
								v74 = and_r(v59, v73);
								v75 = bic_r(v59, v73);
								v76 = any(&v74);
								if v76 {
									v79 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, v37);
									v80 = lda_u64(v50, v74);
									v84 = lda_u32(add64(v80, cat_w(add_r(v67, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
									v87 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v89 = ne64(v79, v87);
									v90 = and_r(v74, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v40);
									v92 = orr_r(v41, v90);
									(v95, v96) = (v91, v92);
									break 'b12;
								} else {
									(v95, v96) = (v40, v41);
									break 'b12;
								}
							}
							'b17: {
								v97 = any(&v75);
								if v97 {
									'b18: {
										v99 = lda_u64(v50, v75);
										v101 = lda_u32(add64(v99, v69), v75);
										v102 = ceq_r(v101, splat(2u32 as u32));
										v104 = orr_r(v102, ceq_r(v101, splat(4u32 as u32)));
										v107 = bsl_r(v75, orr_r(v104, ceq_r(v101, splat(5u32 as u32))), v42);
										v108 = v107;
										v109 = and_r(v75, v108);
										v110 = any(&v109);
										if v110 {
											v119 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a2, a3, v37);
											v120 = ia2646ed4b60e25e8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a0, v67);
											v122 = bsl_r(v109, ne64(v119, v120), v107);
											v125 = v122;
											break 'b18;
										} else {
											v125 = v107;
											break 'b18;
										}
									}
									v126 = v125;
									v127 = and_r(v75, v126);
									v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v95);
									v129 = orr_r(v96, v127);
									(v113, v114, v115) = (v129, v128, v107);
									break 'b17;
								} else {
									(v113, v114, v115) = (v96, v95, v42);
									break 'b17;
								}
							}
							v116 = bic_r(v59, v113);
							v117 = any(&v116);
							if v117 {
								v132 = bsl_r(v116, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40, v41, v42) = (v116, v132, v56, v67, v114, v113, v115);
								continue 'l3;
							} else {
								(v45, v46) = (v113, v114);
								break 'b9;
							}
						} else {
							(v45, v46) = (v41, v40);
							break 'b9;
						}
					} else {
						(v45, v46) = (v41, v40);
						break 'b9;
					}
				}
				v47 = bic_r(v2, v45);
				v48 = bsl_r(v47, splat(if true { u32::MAX } else { 0 }), v46);
				v34 = v48;
				break 'b4;
			}
		} else {
			v32 = ia4131eedef44add5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v20, a1, v24, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3f0d68050599d5e(cx: Cx) {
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
	i0c7eef56c527a8f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_compare`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3f1a1786111700a(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3f340c4971bbba8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = i9d27841891eda2b6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v24, a1, splat(v15 as u32), a2);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `member_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib40289743198f185(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = id996c5bcdeed40aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i43f20e5a60d2cf2d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 1]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i988891969e2fae3f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib467306062206081(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	v0 = k;
	v8 = (l64(a0)[first(&v0)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v0, v10);
	v12 = any(&v11);
	if v12 {
		v14 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
		v15 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
		v16 = add64(a0, splat64(336u64 as u64));
		v17 = lda_u32(v16, v0);
		v18 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v17); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v19 = lda_u32(v16, v0);
		v20 = bsl_r(v0, { let w0 = words1(v15); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v21 = add64(a0, splat64(240u64 as u64));
		v23 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
		v24 = i141df514e66f0719(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v21, v23, v20);
		v26 = cge_r(v14, v24);
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v33 = fla(cx.fp as u64 + 12288, 32);
				v34 = (l64(v21)[first(&v28)] as u64);
				v36 = eq64(v21, splat64(v34 as u64));
				v37 = bic_r(v28, v36);
				v38 = any(&v37);
				if v38 {
					i2eae2d2092b07f8d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v28, v21, v20, v14, v18);
					v42 = fla(cx.fp as u64 + 18944, 32);
					cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 18944), iota(0), 32), &v28, 32);
					break 'b7;
				} else {
					i66604cb0bad80cfb(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v28, v34, v20, v14, v18);
					v46 = fla(cx.fp as u64 + 18944, 32);
					cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 18944), iota(0), 32), &v28, 32);
					break 'b7;
				}
			}
			v49 = fla(cx.fp as u64 + 13824, 104);
			cpy(at((cx.fp as u64 + 13824), iota(0), 104), l64(v21), &v28, 104);
			v51 = fla(cx.fp as u64 + 13864, 104);
			v52 = ld_u32(((cx.fp as u64 + 13864)) as *const u8, iota(0), 104);
			v53 = fla(cx.fp as u64 + 13920, 104);
			v54 = ld_u32(((cx.fp as u64 + 13920)) as *const u8, iota(0), 104);
			ib2540d86c6dee009(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v28, a0, v33, add_r(v52, mul_r(add_r(mul_r(add_r(mul_r(v20, v54), v18), splat(6u32 as u32)), v14), splat(128u32 as u32))));
			return ;
		} else {
			return ;
		}
	} else {
		i9a5c896fcaedd6c9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
		return ;
	}
}

