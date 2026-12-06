//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `merge_digests_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7254c640abae865c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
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
			i106c1ce1caa2ef29(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i316e03f2b0a639c7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i728b1a18d891a050(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_column`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i728bffab8a70fecb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v47: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v16 = mul_r(a4, splat(v15 as u32));
		v21 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = add_r(v16, splat(v21 as u32));
		if ((a3 == 0u32)) {
			v47 = v22;
			break 'b3;
		} else {
			v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(splat(v30 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v34 = clt_r(v32, splat(1024u32 as u32));
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, splat(1024u32 as u32), v32);
			v43 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v45 = add_r(v22, mul_r(v36, splat(v43 as u32)));
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `layer_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72ad737ee79a6983(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: i64;
	let mut v20: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<2, 4>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = i45878526b760105e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72b7c08b52a1e8cb(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72cbd152a8b9a869(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i423085dd0fb456ca(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i423085dd0fb456ca(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72e6604b7de24698(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `span_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72f2f749e911b8f2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72fcc2a499f0c7b3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1200u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 2])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 99u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i14ddb98109cc68bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73068e7909adf89e(cx: Cx) {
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
	ib18e286adfd19f15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i735dcae8aa5c5aa7(cx: Cx) {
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
	i624c8f1391f3ebeb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7389c22d8f6d6bb3(cx: Cx) {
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
	if256354d0373bb98(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7391af5aa93fd0cf(cx: Cx) {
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
	i8b96dce690cb51e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73a6a7c98f7927ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: u32;
	let mut v188: R<2>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(29696)) as *mut u32).add(4 * r), v.0[r], v103.0[r]); } }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v118 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v119 = i6fd81cf063006c62(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(30208), 152);
				zrob((cx.fp as u64).wrapping_add(30208), &v103, 152);
				zro(at((cx.fp as u64).wrapping_add(30208), iota(0), 152), &v103, 36);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(30244), 152);
				zro(at((cx.fp as u64).wrapping_add(30244), iota(0), 152), &v103, 36);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30244)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(30280), 152);
				zro(at((cx.fp as u64).wrapping_add(30280), iota(0), 152), &v103, 72);
				{ let i = words2(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(30280)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(30352), 152);
				{ let i = words2(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(30352)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(30356), 152);
				{ let i = words2(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30356)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = ide7b31e76b82a98a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(37376);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
						v158 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 2])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64).wrapping_add(30208).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words2(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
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
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v188 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words2(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `seq_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73cab208c460f5d3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: i64;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	'b5: {
		v1 = k;
		v9 = 0i64;
		v10 = i38b7dfba651da17f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, a2);
		v11 = lda_u32(a1, v1);
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(a1, splat64(8u64 as u64));
				v19 = lda_u32(v18, v14);
				v20 = lda_u32(v18, v14);
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = lda_u32(a1, v23);
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v28);
					v39 = ia525227ade6dc7c7(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v28, a0, add_r(v37, a2), splat(0u32 as u32));
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = iff1ba82a4b90ce50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v14, v19, v10, bsl_w(v29, splat64((0i64 as i64) as u64), v42));
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73d11080821921f3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i1c6978846170711b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i741fcee1405fbcf3(cx: Cx) {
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
	i32d90e2a3561ea08(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7441179e40808854(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `po_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i745fe5b478542e34(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v226: R<2>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v24 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v38 = ib6f48cbedc0ef3b7(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v39 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v40 = i1b8a90c154705e12(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2, a3, v39);
		v41 = add64(a1, splat64(16u64 as u64));
		v42 = lda_u64(v41, v2);
		v43 = add64(a1, splat64(56u64 as u64));
		v44 = lda_u32(v43, v2);
		v45 = add_r(v44, splat(1448u32 as u32));
		v50 = lda_u32(add64(v42, cat_w(add_r(v45, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v51 = ceq_r(v50, v40);
		v52 = lda_u64(v41, v2);
		v53 = lda_u32(v43, v2);
		v54 = add_r(v53, splat(936u32 as u32));
		v59 = lda_u64(add64(v52, cat_w(add_r(v54, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v60 = i2c8e3c3de64955ca(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v61 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
		v62 = v61;
		v63 = and_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			v66 = lda_u64(a1, v63);
			v68 = lda_u32(add64(a0, splat64(180u64 as u64)), v63);
			v70 = lda_u64(add64(a1, splat64(24u64 as u64)), v63);
			v72 = lda_u64(add64(a1, splat64(32u64 as u64)), v63);
			v73 = i49a4ed86f0fb1650(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v63, a0, v70, v72, a2);
			v74 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v63, a0, v68, v73, splat(4u32 as u32));
			v75 = if0c5bc90eedeefa5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v63, v66, v74);
			v76 = bsl_r(v63, v75, v61);
			v79 = v76;
			break 'b3;
		} else {
			v79 = v61;
			break 'b3;
		}
	}
	'b6: {
		v80 = v79;
		v81 = and_r(v2, v80);
		v82 = any(&v81);
		if v82 {
			{ let i = words2(iota(0)); stj_u32(v81, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v85 = v51;
			v86 = and_r(v81, v85);
			v87 = bic_r(v81, v85);
			v89 = lt64(v59, splat64(65536u64 as u64));
			v90 = bic_r(v86, v89);
			{ let i = words2(iota(0)); stj_u64(v81, bsl_w(v87, splat64(65536u64 as u64), bsl_w(v90, splat64(65536u64 as u64), v59)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v81, orr_r(bsl_r(v87, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v97 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v81, v97, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v99 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v81, 48);
			v103 = v81;
			break 'b6;
		} else {
			v103 = v14;
			break 'b6;
		}
	}
	v104 = bic_r(v2, v103);
	v105 = any(&v104);
	if v105 {
		'b11: {
			v107 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v108 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v109 = i1d5e5703004e8f9e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v104, a0, a1, a2, v107, v108);
			v110 = ceq_r(v109, splat(4294967295u32 as u32));
			v111 = v110;
			v112 = and_r(v104, v111);
			v113 = any(&v112);
			if v113 {
				v116 = lda_u64(a1, v112);
				v118 = lda_u32(add64(a0, splat64(180u64 as u64)), v112);
				v120 = lda_u64(add64(a1, splat64(24u64 as u64)), v112);
				v122 = lda_u64(add64(a1, splat64(32u64 as u64)), v112);
				v123 = i49a4ed86f0fb1650(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, a0, v120, v122, a2);
				v124 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, a0, v118, v123, splat(5u32 as u32));
				v125 = ib6f48cbedc0ef3b7(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v112, a0, a1, a2);
				v126 = i67ff6e35a8f1af96(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v112, v116, v124, v125);
				v128 = bsl_r(v112, cne_r(v126, splat(4294967295u32 as u32)), v110);
				v131 = v128;
				break 'b11;
			} else {
				v131 = v110;
				break 'b11;
			}
		}
		v132 = v131;
		v133 = and_r(v104, v132);
		v134 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v133, 48);
		v136 = orr_r(v103, v133);
		v137 = bic_r(v104, v136);
		v138 = any(&v137);
		if v138 {
			'b18: {
				v140 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v142 = cne_r(v140, splat(4294967295u32 as u32));
				v143 = and_r(v137, v142);
				v144 = bic_r(v137, v142);
				v145 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v147 = bsl_r(v144, v146, v145);
				v148 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v149 = ic5a8be4c9533760c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v137, v38, v40, v148);
				{ let i = words2(iota(0)); stj_u32(v137, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v151 = ieedb0a151b2f76c0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v137, a0, v147, 0u64, 0u32);
				{ let i = words2(iota(0)); stj_u64(v137, v151, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v153 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v155 = id1adc6934301b2e7(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v137, a0, v147, v149, v153, add64(v24, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v137, v155, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v157 = i2c8e3c3de64955ca(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v137, a0, a1, a2);
				v159 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
				v160 = and_r(v137, v159);
				v161 = any(&v160);
				if v161 {
					'b19: {
						{ let i = words2(iota(0)); stj_u64(v160, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v160, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v166 = v51;
						v167 = and_r(v160, v166);
						v168 = any(&v167);
						if v168 {
							v176 = lt64(v59, splat64(65536u64 as u64));
							v177 = bic_r(v167, v176);
							{ let i = words2(iota(0)); stj_u64(v167, bsl_w(v177, splat64(65536u64 as u64), v59), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v167, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v183 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v160, orr_r(v183, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v160, v186, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v160, 48);
					v189 = orr_r(v136, v160);
					v171 = v189;
					break 'b18;
				} else {
					v171 = v136;
					break 'b18;
				}
			}
			v172 = bic_r(v137, v171);
			v173 = any(&v172);
			if v173 {
				'b26: {
					v191 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v192 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v193 = ia4d89eb43a5137e2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v172, a0, a1, a2, v147, v40, v191, v192);
					v194 = v51;
					v195 = bic_r(v172, v194);
					{ let i = words2(iota(0)); stj_u64(v172, bsl_w(v195, v193, v59), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v198 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v172, bsl_r(v195, v198, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v203 = cne_r(v201, splat(0u32 as u32));
					v204 = and_r(v172, v203);
					v205 = any(&v204);
					if v205 {
						'b27: {
							v208 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v210 = lt64(splat64(65536u64 as u64), v208);
							v211 = and_r(v204, v210);
							v212 = any(&v211);
							if v212 {
								{ let i = words2(iota(0)); stj_u64(v211, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v226 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v204, orr_r(v226, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v215 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v172, v215, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v217 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v219 = cne_r(v217, splat(0u32 as u32));
					v220 = bic_r(v172, v219);
					v221 = any(&v220);
					if v221 {
						v230 = i50d7d4f12bb3dcd0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v220, a0, a1, a2, a3, v193);
						v231 = bsl_w(v220, v230, splat64(18446744073709551615u64 as u64));
						v234 = v231;
						break 'b30;
					} else {
						v234 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v236 = ne64(v234, splat64(18446744073709551615u64 as u64));
					v237 = and_r(v172, v236);
					v238 = any(&v237);
					if v238 {
						{ let i = words2(iota(0)); stj_u64(v237, v234, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v172, 48);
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

/// `wv_xbound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i74cf71e00bb07553(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v67: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v161: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v255: R<4>;
	let mut v259: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v191: R<4>;
	let mut v195: R<4>;
	let mut v291: R<4>;
	let mut v295: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v324: R<4>;
	let mut v325: u64;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v333: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v351: bool;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<4>;
	let mut v371: u64;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v379: R<4>;
	let mut v383: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v396: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: u64;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v398: R<2>;
	let mut v416: R<4>;
	let mut v420: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32(add64(v28, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v33 = ie86f5756239b4049(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v38 = lda_u32(add64(v34, v36), v1);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(208u64 as u64));
						v58 = ie4d97a02e7824e9e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((cx.fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v61);
							v78 = ib658668118045cf8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((cx.fp as u64).wrapping_add(35840), 56);
						cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((cx.fp as u64).wrapping_add(35880), 56);
						v96 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((cx.fp as u64).wrapping_add(35884), 56);
						v101 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
						v117 = lda_u32(add64(v113, splat64(324u64 as u64)), v50);
						v124 = lda_u32(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v117, v115), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
						v126 = i26a412c98854efab(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v50, a0, v33, v40, v124);
						v127 = lda_u64(v25, v50);
						v129 = ied32aa2db7a7fe52(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v50, v127, add64(a0, splat64(208u64 as u64)), v33);
						v131 = cne_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v50, v131);
						v133 = bic_r(v50, v131);
						v134 = any(&v132);
						if v134 {
							v142 = ia5d8f19754b4582a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v132, a0, a1, v129);
							v145 = v142;
							break 'b17;
						} else {
							v145 = splat(v12 as u32);
							break 'b17;
						}
					}
					v146 = bsl_r(v133, splat(0u32 as u32), v145);
					v148 = ceq_r(v126, splat(4294967295u32 as u32));
					v149 = and_r(v50, v148);
					v150 = bsl_r(v149, v146, v65);
					v151 = orr_r(v66, v149);
					v152 = bic_r(v50, v151);
					v153 = any(&v152);
					if v153 {
						'b29: {
							v155 = ceq_r(v40, splat(4u32 as u32));
							v156 = v155;
							v157 = and_r(v152, v156);
							v158 = any(&v157);
							if v158 {
								v161 = lda_u64(v25, v157);
								v168 = lda_u32(add64(v161, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v157);
								v170 = bsl_r(v157, ceq_r(v168, splat(4294967295u32 as u32)), v155);
								v173 = v170;
								break 'b29;
							} else {
								v173 = v155;
								break 'b29;
							}
						}
						v174 = v173;
						v175 = and_r(v152, v174);
						v176 = bsl_r(v175, splat(0u32 as u32), v150);
						v177 = orr_r(v151, v175);
						v178 = bic_r(v152, v177);
						v179 = any(&v178);
						if v179 {
							'b44: {
								v181 = fla((cx.fp as u64).wrapping_add(10752), 368);
								v182 = fla((cx.fp as u64).wrapping_add(22528), 368);
								v183 = (l64(a0)[first(&v178) & 7] as u64);
								v185 = eq64(a0, splat64(v183 as u64));
								v186 = bic_r(v178, v185);
								v187 = any(&v186);
								if v187 {
									ic301e9202b9d1a41(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, a0, a1, v33, v126);
									v191 = fla((cx.fp as u64).wrapping_add(70656), 368);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								} else {
									iec651a68997c9bdb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, v183, a1, v33, v126);
									v195 = fla((cx.fp as u64).wrapping_add(70656), 368);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v178, 368);
							ibcb69c9386a78a8e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, a0, v181, v33, v129);
							v200 = i9b02db43519932cc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, v181);
							v202 = bsl_r(v178, add_r(v200, v146), v176);
							v203 = orr_r(v177, v178);
							(v137, v138) = (v203, v202);
							break 'b16;
						} else {
							(v137, v138) = (v177, v176);
							break 'b16;
						}
					} else {
						(v137, v138) = (v151, v150);
						break 'b16;
					}
				} else {
					(v137, v138) = (v66, v65);
					break 'b16;
				}
			}
			v139 = bic_r(v44, v137);
			v140 = any(&v139);
			if v140 {
				'b28: {
					v205 = lda_u64(v25, v139);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
					v213 = lda_u64(v25, v139);
					v219 = lda_u32(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v139, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((cx.fp as u64).wrapping_add(41728), 80);
							v227 = (l64(a0)[first(&v222) & 7] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								i7756741c8945ff5f(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v222, a0, v212);
								v255 = fla((cx.fp as u64).wrapping_add(53760), 80);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							} else {
								ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v222, v227, v212);
								v259 = fla((cx.fp as u64).wrapping_add(53760), 80);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							}
						}
						v263 = ld_u32(((cx.fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v264 = bsl_r(v222, v263, splat(0u32 as u32));
						v234 = v264;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v139);
					v237 = lda_u32(add64(v235, v36), v139);
					v241 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v139, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = i1f3122d3055873a8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0);
					v245 = add64(a0, splat64(208u64 as u64));
					v246 = i60fb8067817f4f1a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, v245, v243, v244);
					v248 = i60fb8067817f4f1a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, v245, sub_r(R([vdupq_n_u32(0); 2]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v139, v250);
					v252 = any(&v251);
					if v252 {
						v268 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
						v269 = and_r(v251, v268);
						v270 = bsl_r(v269, splat(0u32 as u32), v138);
						v271 = orr_r(v137, v269);
						v272 = bic_r(v251, v271);
						v273 = any(&v272);
						if v273 {
							'b45: {
								v281 = fla((cx.fp as u64).wrapping_add(11776), 368);
								v282 = fla((cx.fp as u64).wrapping_add(23552), 368);
								v283 = (l64(a0)[first(&v272) & 7] as u64);
								v285 = eq64(a0, splat64(v283 as u64));
								v286 = bic_r(v272, v285);
								v287 = any(&v286);
								if v287 {
									i0b9e7e8dfc0fa9ca(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, a0, v212);
									v291 = fla((cx.fp as u64).wrapping_add(53760), 368);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								} else {
									id528aef835c229bf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, v283, v212);
									v295 = fla((cx.fp as u64).wrapping_add(53760), 368);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v272, 368);
							v299 = i9b02db43519932cc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, v281);
							v300 = bsl_r(v272, v299, v270);
							v301 = orr_r(v271, v272);
							(v276, v277) = (v301, v300);
							break 'b37;
						} else {
							(v276, v277) = (v271, v270);
							break 'b37;
						}
					} else {
						(v276, v277) = (v137, v138);
						break 'b37;
					}
				}
				v278 = bic_r(v139, v276);
				v279 = any(&v278);
				if v279 {
					'b50: {
						v303 = v246;
						v304 = and_r(v278, v303);
						v305 = bic_r(v278, v303);
						v306 = any(&v304);
						if v306 {
							'b53: {
								v309 = bic_r(v304, v250);
								v310 = any(&v309);
								if v310 {
									'b56: {
										v324 = fla((cx.fp as u64).wrapping_add(41728), 80);
										v325 = (l64(a0)[first(&v309) & 7] as u64);
										v327 = eq64(a0, splat64(v325 as u64));
										v328 = bic_r(v309, v327);
										v329 = any(&v328);
										if v329 {
											i7756741c8945ff5f(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v309, a0, v219);
											v336 = fla((cx.fp as u64).wrapping_add(53760), 80);
											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										} else {
											ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v309, v325, v219);
											v340 = fla((cx.fp as u64).wrapping_add(53760), 80);
											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										}
									}
									v344 = ld_u32(((cx.fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v345 = bsl_r(v309, v344, splat(0u32 as u32));
									v332 = v345;
									break 'b53;
								} else {
									v332 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v333 = sub_r(v332, v234);
							v313 = v333;
							break 'b50;
						} else {
							v313 = splat(v12 as u32);
							break 'b50;
						}
					}
					v314 = bsl_r(v305, splat(0u32 as u32), v313);
					v317 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
					v318 = and_r(v278, v317);
					v319 = bsl_r(v318, v314, v277);
					v320 = orr_r(v276, v318);
					v321 = bic_r(v278, v320);
					v322 = any(&v321);
					if v322 {
						(v349, v350) = (v321, v219);
						'l57: loop {
							'b62: {
								v351 = any(&v349);
								if v351 {
									v362 = cne_r(v350, splat(4294967295u32 as u32));
									v365 = and_r(v362, cne_r(v350, v212));
									v366 = and_r(v349, v365);
									v367 = any(&v366);
									if v367 {
										'b67: {
											v370 = fla((cx.fp as u64).wrapping_add(12288), 80);
											v371 = (l64(a0)[first(&v366) & 7] as u64);
											v373 = eq64(a0, splat64(v371 as u64));
											v374 = bic_r(v366, v373);
											v375 = any(&v374);
											if v375 {
												i7756741c8945ff5f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v366, a0, v350);
												v379 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											} else {
												ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v366, v371, v350);
												v383 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											}
										}
										v387 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v388 = bsl_r(v366, v387, v350);
										v389 = bic_r(v366, v320);
										(v349, v350) = (v389, v388);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v354 = cne_r(v350, v212);
							v355 = and_r(v321, v354);
							v357 = bsl_r(v355, add_r(v314, v234), v319);
							v358 = orr_r(v320, v355);
							v359 = bic_r(v321, v358);
							v360 = any(&v359);
							if v360 {
								(v393, v394, v395) = (v359, v219, v314);
								'l68: loop {
									'b73: {
										v396 = any(&v393);
										if v396 {
											v401 = cne_r(v394, v212);
											v402 = and_r(v393, v401);
											v403 = any(&v402);
											if v403 {
												'b76: {
													v406 = fla((cx.fp as u64).wrapping_add(12288), 80);
													v407 = fla((cx.fp as u64).wrapping_add(14848), 80);
													v408 = (l64(a0)[first(&v402) & 7] as u64);
													v410 = eq64(a0, splat64(v408 as u64));
													v411 = bic_r(v402, v410);
													v412 = any(&v411);
													if v412 {
														i7756741c8945ff5f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, a0, v394);
														v416 = fla((cx.fp as u64).wrapping_add(44544), 80);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													} else {
														ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, v408, v394);
														v420 = fla((cx.fp as u64).wrapping_add(44544), 80);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v402, 80);
												v425 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v426 = i70d934b5109173b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, v406);
												v428 = bsl_r(v402, add_r(v395, v426), v395);
												v429 = bsl_r(v402, v425, v394);
												v430 = bic_r(v402, v358);
												(v393, v394, v395) = (v430, v429, v428);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v398 = bsl_r(v359, v395, v357);
									v54 = v398;
									break 'b5;
								}
							} else {
								v54 = v357;
								break 'b5;
							}
						}
					} else {
						v54 = v319;
						break 'b5;
					}
				} else {
					v54 = v277;
					break 'b5;
				}
			} else {
				v54 = v138;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7500228eb996d68c(cx: Cx) {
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
	ibbe8ce4d9f8497c7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i750e31f7f74b05a1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i64d14a43c88a6e4b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i95cceb10df90a8ce(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `enc_dict`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i752f5d734afe8622(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(8192);
		v24 = (cx.fp as u64).wrapping_add(10240);
		ib06a2fce0b72014e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, v15, v16);
		v26 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (cx.fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (cx.fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (cx.fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (cx.fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (cx.fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (cx.fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (cx.fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `po_admitted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i75636f5073521e71(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v20: i32;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	'b3: {
		v5 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v5);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i2c8e3c3de64955ca(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v25, a0, a1, a2);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 2])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v5, v34);
		v36 = bic_r(v5, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = add64(a1, splat64(24u64 as u64));
				v42 = lda_u64(v41, v36);
				v44 = lda_u64(add64(a1, splat64(32u64 as u64)), v36);
				v45 = i49a4ed86f0fb1650(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v36, a0, v42, v44, a2);
				v46 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v36, a0, v40, v45, splat(5u32 as u32));
				v47 = lda_u64(a1, v36);
				v49 = lda_u32(add64(v47, splat64(408u64 as u64)), v36);
				v50 = cat_w(v49, R([vdupq_n_u32(0); 2]));
				v51 = lda_u64(a1, v36);
				v53 = lda_u32(add64(v51, splat64(412u64 as u64)), v36);
				v54 = cat_w(v53, R([vdupq_n_u32(0); 2]));
				v55 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v56 = lda_u32(v21, v36);
				v57 = lda_u64(v41, v36);
				v59 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v60 = fla((cx.fp as u64).wrapping_add(42752), 368);
				v61 = fla((cx.fp as u64).wrapping_add(54528), 368);
				v62 = (l64(a0)[first(&v36) & 7] as u64);
				v64 = eq64(a0, splat64(v62 as u64));
				v65 = bic_r(v36, v64);
				v66 = any(&v65);
				if v66 {
					i0b9e7e8dfc0fa9ca(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v36, a0, v56);
					v72 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v36, 368);
					break 'b9;
				} else {
					id528aef835c229bf(Cx { fp: cx.fp.wrapping_add(78336), ..cx }, v36, v62, v56);
					v76 = fla((cx.fp as u64).wrapping_add(96256), 368);
					cpyb((cx.fp as u64).wrapping_add(54528), (cx.fp as u64).wrapping_add(96256), &v36, 368);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(54528), &v36, 368);
			v80 = fla((cx.fp as u64).wrapping_add(43056), 368);
			{ let i = words2(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(43056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(43032), 368);
			{ let i = words2(iota(0)); stj_u64(v36, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(43032)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v84 = fla((cx.fp as u64).wrapping_add(43016), 368);
			{ let i = words2(iota(0)); stj_u64(v36, v57, |j| (((cx.fp as u64).wrapping_add(43016)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(43024), 368);
			{ let i = words2(iota(0)); stj_u64(v36, v59, |j| (((cx.fp as u64).wrapping_add(43024)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v88 = fla((cx.fp as u64).wrapping_add(66560), 368);
			cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(42752), &v36, 368);
			v90 = fla((cx.fp as u64).wrapping_add(22016), 368);
			cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(66560), &v36, 368);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v36, 368);
			v93 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v36, v55);
			(v95, v96, v97, v98) = (v36, v93, v35, splat(if true { u32::MAX } else { 0 }));
			'l10: loop {
				'b15: {
					v99 = any(&v95);
					if v99 {
						v107 = cne_r(v96, splat(4294967295u32 as u32));
						v108 = and_r(v95, v107);
						v109 = any(&v108);
						if v109 {
							'b20: {
								v112 = lda_u32(v21, v108);
								v113 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v108, a0, v112, v96, splat(2u32 as u32));
								v115 = ne64(v113, v46);
								v116 = and_r(v108, v115);
								v117 = bic_r(v108, v116);
								v118 = bic_r(v117, v97);
								v119 = any(&v118);
								if v119 {
									'b21: {
										v122 = lda_u32(v21, v118);
										v123 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v118, a0, v122, v96, splat(3u32 as u32));
										v124 = lda_u32(v21, v118);
										v125 = i15f6da58d372d99b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v118, a0, v124, v96, splat(4u32 as u32));
										v126 = eq64(v123, v50);
										v127 = eq64(v123, v54);
										v128 = v127;
										v129 = and_r(v118, v128);
										v130 = bic_r(v118, v128);
										v131 = any(&v129);
										if v131 {
											v139 = i4120487a201f695c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v129, a0, a1, v125, a3);
											v140 = and_r(v139, splat(1));
											v143 = v140;
											break 'b21;
										} else {
											v143 = splat(v20 as u32);
											break 'b21;
										}
									}
									'b26: {
										v144 = any(&v130);
										if v144 {
											v146 = ibcd1f4606b92febb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v130, a0, a1, a2, a3, true, v126, v125);
											v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
											v151 = v148;
											break 'b26;
										} else {
											v151 = v143;
											break 'b26;
										}
									}
									v152 = cne_r(v151, R([vdupq_n_u32(0); 2]));
									v153 = ibcd1f4606b92febb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v118, a0, a1, a2, a3, false, v126, v125);
									v155 = orr_r(v153, and_r(v127, v152));
									v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 2])), v155);
									v159 = and_r(v118, v158);
									v160 = bsl_r(v159, splat(if false { u32::MAX } else { 0 }), v98);
									v161 = orr_r(v97, v159);
									(v134, v135) = (v161, v160);
									break 'b20;
								} else {
									(v134, v135) = (v97, v98);
									break 'b20;
								}
							}
							v136 = bic_r(v108, v134);
							v137 = any(&v136);
							if v137 {
								v163 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v136, v55);
								(v95, v96, v97, v98) = (v136, v163, v134, v135);
								continue 'l10;
							} else {
								(v101, v102) = (v134, v135);
								break 'b15;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b15;
						}
					} else {
						(v101, v102) = (v97, v98);
						break 'b15;
					}
				}
				v103 = bic_r(v36, v101);
				v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v102);
				v69 = v104;
				break 'b8;
			}
		} else {
			v69 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v69;
}

/// `rl_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i75b01d1845ec2fa3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i5fe15a693581adab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i31e39d665370abfc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = ia3287c94a5e5b0e5(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v55 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v56 = ief813c54c8cad951(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = ibfdafa87fbfd59bd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i75ff2184dec9e4c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ic_run_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i76055933633c4102(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v78: R<2>;
	'b5: {
		v7 = k;
		v11 = 0u32;
		v15 = (l64(a0)[first(&v7) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v11 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = i008d6f374e94b0e6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 2]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<2, 4>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<2, 4>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 2]))), v28);
				v68 = lda_u64(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v28);
				v70 = shrv64(v64, and_r(lo::<2, 4>(cat_w(v60, R([vdupq_n_u32(0); 2]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<2, 4>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 2]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = ic9a61e2853b283c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

